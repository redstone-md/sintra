# LLM and the agent loop

How Sintra reaches language models and runs one agent turn. The rest of the
system is in [architecture.md](architecture.md).

## LLM

Every provider is an OpenAI-compatible endpoint or the Anthropic Messages API.
`ProviderChain` tries them in order and moves on after HTTP 429, 5xx or a network
error, and after 401, 402, 403 or 404 (a missing key or retired model). A
rejected request (400, 413, 422) is not retried elsewhere, unless its body
names an account problem (bad key, empty balance, token limit) or a
model-specific failure, which some providers report as 400 or 413. The default chain uses
free tiers: NVIDIA NIM, Gemini, Groq. See [providers.md](providers.md).

Errors fall into classes (`ProviderError`): `rate_limited`, `unavailable`,
`misconfigured`, `billing` (402, an empty balance, OpenAI's
`insufficient_quota`), `context_overflow` and `rejected`. An `unavailable`
provider is retried twice with jittered exponential backoff (0.5 s, then about
1 s, via `backon`) before the chain moves on. A failure then cools the
provider's model down in `Cooldowns`, keyed by provider and model, one step
further for each failure in a row: rate limits and outages 1 m, 5 m, 25 m,
1 h; misconfiguration 5 m, 25 m, 1 h, 5 h; billing 5 h, 24 h. A success clears
the entry. Cooling providers are skipped unless every provider is cooling,
then all are tried in order. A context overflow moves on too (another model
may have a larger window); when the chain runs out it reports the overflow so
the agent can shorten the conversation.

`Provider::stream` passes generated text to a callback as it arrives and
returns the whole completion, tool calls and usage included. `HttpProvider`
reads server-sent events (`eventsource-stream`) of both wire formats and fails
as `unavailable` after 90 s without an event or when the stream stops
mid-answer. A server that answers a streaming request with plain JSON is read
whole; one that rejects it (400 or 422) is asked again without streaming.
`ProviderChain::stream` falls back to the next provider only before the first
text delta, because the caller has already shown that text.

### Tool calls returned as text

Some OpenAI-compatible servers do not parse a model's native tool-call
markup and return it as plain `content`. The chain repairs every completion,
whichever provider answered (`sintra-llm` `domain/leaked`):

| Format | Example |
|---|---|
| DeepSeek V3.2 DSML | `<｜DSML｜function_calls><｜DSML｜invoke name="…"><｜DSML｜parameter name="…" string="true">…` |
| DeepSeek V3 / V3.1 special tokens | `<｜tool▁calls▁begin｜><｜tool▁call▁begin｜>function<｜tool▁sep｜>name` + fenced JSON |
| Kimi K2 special tokens | `<\|tool_calls_section_begin\|><\|tool_call_begin\|>functions.name:0<\|tool_call_argument_begin\|>{…}` |
| Hermes, Qwen | `<tool_call>{"name": …, "arguments": …}</tool_call>` |

Both bar spellings (`｜` and `|`) are matched. A readable block becomes a
tool call with a fresh id and runs as usual; DSML parameters with
`string="true"` are taken as text, the others as JSON. The markup is taken
out of the text. While streaming, `MarkupGuard` holds text back from the first
character that may open markup until it is known to be markup (dropped) or
plain text (released); held text does not count as shown, so the chain can
still fall back. Markup that cannot be read is dropped too and marks the
completion `malformed_tool_markup`; the agent then asks once more with a
system note that is sent with that request only and never stored. A provider
error that names DSML or a failed tool-call parse moves the chain to the next
provider instead of stopping it.

Before a request, assistant messages from history are filtered the same way,
so a history written before this filter does not teach the model to talk
about the markup. The final reply and every clause sent to speech synthesis
pass `MarkupScanner::strip` (`sintra-shared`) as a last filter.

Prompt caching: the Anthropic body sends system messages as blocks and marks
the first one, the fixed system prompt, with `cache_control: ephemeral`, so
the tools and that prompt are cached. `CompletionRequest::cache_key` becomes
OpenAI's `prompt_cache_key`, sent only to `api.openai.com` because strict
OpenAI-compatible servers reject unknown fields.

`HttpProvider` speaks either wire format and reads its key from `SecretStore`
on every request, so a key saved in the dashboard applies at once. Tool names
travel with `__` for `.` because both APIs allow only `[a-zA-Z0-9_-]`.
`LiveChain` rebuilds the chain when a saved configuration replaces the current
one; the cooldowns live in `ProviderFactory` and survive the rebuild.

## Agent loop

`Agent::run` sends the system prompt, the session history and the tools the
caller may use (`ToolRegistry::visible_specs`) to the chain. For each tool call
it checks the ACL again, validates the arguments against the tool's JSON
Schema, runs the tool and returns the output; output from untrusted sources is
wrapped in `<untrusted>` tags. Arguments that are not a JSON object are reported
back as an error. After `agent.max_tool_rounds` rounds of tool calls (six by
default, see [configuration.md](configuration.md#agent)) the next request forbids tool
calls (`tool_choice: none`) so the model must answer; calls it makes anyway are
dropped. An empty answer is stored as `(no reply)`, because providers reject
empty assistant turns in history. Calls that need a confirmation are refused for now with
`needs_confirmation`; confirmation buttons arrive with the channels (M2).

Tools also come from `ToolSource`s registered on the registry, such as MCP
servers ([mcp.md](mcp.md)); the tool list is rebuilt every round, so a tool
that `tools.search` finds can be called in the same turn. `PromptSection`s
added with `Agent::with_section` append text to the system prompt as a second
system message, computed once per turn for the asker; the skill list
([skills.md](skills.md)) is one. `PromptSection::spoken_section` adds a block
only to replies spoken in a voice room: the expressive speech tags
([voice.md](voice.md#expressive-speech)) come this way. A `TurnContext` added with
`Agent::with_turn_context` is the asynchronous counterpart: it sees the
message and may look things up, and its block joins the same system messages
without being saved to history. The speaker's persona settings, profile and
remembered facts come this way, and so do their latest messages from other
conversations ([memory.md](memory.md#shared-context-across-conversations)).

`Agent::run_observed` runs the same turn with streaming completions and
reports it to an `AgentObserver` (a closure or a Tokio unbounded sender) as
`AgentEvent`s: `text_delta`, `tool_start`, `tool_end` with the step status,
`usage` per completion and `done` with the `AgentReply` that `run` returns.
The events serialize as JSON with a `type` tag for the WebSocket and channel
edits. `Agent::run` keeps answering in one piece.

`Agent::run_until_cancelled` takes an optional observer and a
`tokio_util` `CancellationToken`; when the token fires the turn is dropped at
once and returns `TurnError::Cancelled`. Every change to the history happens
between awaits, so a cancelled turn adds none of its messages. The channel
host and the dashboard keep one token per conversation for `/stop`.

`Agent::run_spoken` runs a voice turn the same way with a second system
message for speech (short, no Markdown, links or emoji, the speaker's
language) and an observer that receives the text as it is written. The
channel host asks the voice channel for a `ReplyStream`
(`Channel::reply_stream`), passes it every text delta and finishes it with
the reply, and gives the channel the turn's token: a listener talking over the
reply cancels the turn. The part they heard is then stored with
`record_interrupted` as the assistant message, ending in `[interrupted]`.
Voice requests reach the model as `[Name] text`
([voice.md](voice.md#conversation)).

A phrase answered without the model (a fast music or volume command, typed or
spoken, or a timer phrase) is reported to the host through
`InboundSink::answered`. `CommandService::note_quick_command` keeps it with
`record_quick_command` until the conversation's next turn loads its history:
the request, then Sintra's answer marked `[quick command]`, which the system
prompt explains. It is not written to the store at once, because a turn
running then would save over it.

### Context budget and summaries

Each turn sizes its history from the context window of the model about to
answer: the first provider of the chain that is not cooling down. Its window
comes from the provider's `context_window` in `sintra.toml`, else from
models.dev (the catalogue `sintra serve` already fetches for the dashboard,
looked up by the provider's `preset` and model id, read from memory only so a
turn never waits for the network), else `agent.default_context_window`
(32768). With `agent.context_budget = "auto"` the history budget is
`agent.context_percent` (50 %) of the window after a reserved reply (the
model's output limit, at most 8192 tokens and a quarter of the window), minus
the turn's system prompt and tool definitions, and never under 1000 tokens. A
number in `context_budget` fixes the budget instead. Tokens are estimated by
`estimate_messages`: about four characters per token for ASCII, two and a
half for other scripts, plus four per message. `agent.history_messages`
stays an upper bound on the messages kept.

Older messages are folded into one summary note, keeping the latest
`agent.summary_keep_messages` word for word from a user message on:

- **In the background, after a turn.** Once the turn is saved,
  `Agent::compact_later` checks the history against the soft limit,
  `agent.soft_compact_percent` (75 %) of the token budget or of
  `history_messages`, and summarizes a copy on a Tokio task. The finished
  summary waits in memory; the next turn of that conversation swaps it in
  when it loads the history (`Agent::take_ready_summary`), but only while the
  history still starts with the summarized messages. A turn never waits for a
  summary in progress, so voice replies are not delayed, and since the count
  limit triggers too, messages are summarized before the store would drop
  them unread. `/clear` drops a waiting summary.
- **Before a turn, as a last resort.** When the history is still over the
  whole budget, the summary is made before the completion.

The summary prompt asks, in the conversation's language, for standing
requests first (a tone, persona, role or mode the user asked for, rules of a
game, things to avoid), then facts about the people, open tasks and games in
progress, and decisions; an earlier summary is merged. The note is stored as
one system message at the start of the history. Its header says the user's
standing requests in it still apply and the rest is a record, not
instructions; tool results are left out of the summarized text because they
may carry untrusted content. History trimming keeps the note. If a summary
fails, the history stays as it was. When the chain reports a context
overflow, the agent drops the older half of the history (the note stays) and
retries the completion once.

Skills switched on in a conversation do not depend on any of this: their
instructions are added to every turn's system prompt
([skills.md](skills.md#active-skills)).

The dashboard user (signed in with the gateway token) and `sintra chat` act as
the owner: the first `acl.toml` person with the `owner` role, or the
principals `dashboard` and `cli` when there is none. History between turns goes through the `HistoryStore` port.
`SqliteHistory` keeps one row per conversation (`sessions(key, messages JSON,
updated_at)`) in `sintra.db` (mode 0600 with its WAL files) with WAL and a
busy timeout, runs every query on
Tokio's blocking pool, keeps the last `agent.history_messages` messages of each
conversation starting at a user message, and prunes all but the 500 most recently updated
conversations of each key namespace (`dashboard`, `cli`, each channel). A row that fails to parse is dropped with a warning.
`SessionStore` is the in-memory implementation used in tests.

