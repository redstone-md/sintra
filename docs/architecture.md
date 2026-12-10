# Architecture

Sintra is a self-hosted assistant that talks in Discord voice and text, Telegram,
Slack and on smart speakers. It uses MCP servers and skills, and it runs on a
Raspberry Pi 4 with 4 GB of RAM.

## Processes

```mermaid
flowchart LR
    subgraph pi["Raspberry Pi 4"]
        core["sintra<br/>agent, channels, Discord voice,<br/>music mixer, tools, memory"]
        speech["sintra-speech<br/>VAD, STT, TTS, wake word<br/>(sherpa-onnx)"]
        core <-- "UDS: PCM frames + events" --> speech
    end
    discord(("Discord<br/>gateway + voice"))
    tg(("Telegram"))
    slack(("Slack"))
    llm(("OpenAI-compatible LLMs<br/>NIM, Gemini, Groq, ..."))
    mcp["MCP servers<br/>(child processes or HTTP)"]
    music(("radio-browser, SoundCloud,<br/>YouTube, Spotify"))
    core --- discord & tg & slack
    core --> llm
    core --> mcp
    core --> music
```

- **`sintra`** is one Rust binary. It holds the Discord gateway and voice
  connection (`serenity` + `songbird` with `davey` for DAVE end-to-end
  encryption) in the same process, so no split handshake is needed.
- **`sintra-speech`** is a separate binary and the only one with native ML code:
  ONNX Runtime, sherpa-onnx and the espeak-ng phonemizer used by Piper. A crash
  there cannot take the agent down, and the process can run on another machine
  in the LAN. The protocol is in `crates/sintra-speech-protocol`.
- Cloud speech providers, when enabled, are called from `sintra` directly; they
  are plain WebSocket or HTTP clients.

Both binaries are GPL-3.0-or-later.

## Crates

Code is grouped by domain. Each crate keeps its layers inside:
`domain/` (types and ports, no I/O), `application/` (use cases over the ports)
and `infrastructure/` for adapters (files, HTTP, SQLite, Telegram, Discord).

| Crate | Domain |
|---|---|
| `sintra-shared` | Shared kernel: `DomainError`, typed ids, `Locale` |
| `sintra-identity` | Principals, roles, assurance, `acl.toml` (`Acl`: policy and `Directory` of people), `ToolGate` |
| `sintra-llm` | `Provider` port, message model, `ProviderChain` fallback, HTTP adapters (OpenAI-compatible, Anthropic), `LiveChain` |
| `sintra-agent` | Agent loop over the chain and the tool registry, `HistoryStore` port with in-memory and SQLite history |
| `sintra-tools` | `Tool` port, risk levels, ACL-aware `ToolRegistry`, built-in tools (`time.now`; `music.*` and `voice.*` over `VoiceControl`) |
| `sintra-channels` | `Channel` and `ChannelFactory` ports, capability flags, inbound and outbound events, reply splitting, group addressing (`GroupAddressing`), the native command menus (`COMMAND_MENU`, `VOICE_MENU`); the Telegram and Discord adapters and their member-count cache in `infrastructure/`, behind the `telegram` and `discord` features; Discord voice rooms, music and spoken replies (`VoiceHub`, songbird) |
| `sintra-host` | `ChannelHost` (channel message to agent turn to reply), `CommandService` (slash commands, per-conversation cancellation and model choice, shared with the dashboard), `ChannelSupervisor`, channel status |
| `sintra-media` | `MusicQuery`, `MusicSource` port, `SourceRouter`, `MusicCatalog`, genre dictionary; `RadioBrowser` and `YtDlp` sources |
| `sintra-voice` | Addressing by name, fast-path grammars for music and volume, `VoiceRouter`, `VoiceCommand` and the `VoiceControl` port, the `SpeechPort` with `LoopbackSpeech` and `SocketSpeech`, `SpeakerPipeline` (48 kHz stereo to 16 kHz mono frames) |
| `sintra-config` | `sintra.toml` schema, hardware profiles, validation, `ConfigStore` and `SecretStore` |
| `sintra-catalog` | Provider presets and the models.dev model catalogue |
| `sintra-gateway` | HTTP API for the web dashboard, bearer-token auth, static files |
| `sintra-speech-protocol` | Messages and socket framing between `sintra` and `sintra-speech` |
| `sintra-speech` | Speech binary: Silero VAD, streaming zipformer STT, Piper TTS (sherpa-onnx), model downloads ([speech.md](speech.md)) |
| `sintra` | Composition root and CLI |

Dependencies point inward: adapters depend on ports, ports depend on the shared
kernel, and no domain reaches into another's internals. Channels do not know the
agent: `sintra-host` depends on both and joins them.

## Gateway

`sintra serve` starts an axum server for the web dashboard. Layers in
`sintra-gateway`: `domain/` (token, DTOs, errors), `application/`
(`TokenAuth`, `StatusService`, `ConfigService`, `SecretService`,
`CatalogService`, `ParseService`) and `presentation/http/` (routes, auth
middleware, JSON errors). Routes and payloads are in [api.md](api.md).

The services share one `ConfigStore`: a saved configuration is written to
`sintra.toml` atomically and becomes current at once, so `/status` and
`/parse` see the new profile and names without a restart. Keys entered in the
dashboard go to `SecretStore` (ADR 0007). The model catalogue is fetched from
models.dev on first use and cached for six hours; when a refresh fails the
cached copy is served.

- Every `/api/v1` request needs `Authorization: Bearer <SINTRA_GATEWAY_TOKEN>`,
  compared in constant time. The client address and `X-Forwarded-*` headers
  are not trusted. Failures return 401 `{"error":"unauthorized"}`.
- Errors are JSON: `{"error": "..."}`. Bodies are limited to 64 KiB and
  phrases to 500 characters.
- With `--web-dir`, other paths serve the built dashboard, falling back to
  `index.html` for client-side routes.

The default listen address is `127.0.0.1:7400`. To reach it from the LAN,
put it behind a reverse proxy with TLS; the gateway speaks plain HTTP.

## Channels

`sintra serve` runs a `ChannelSupervisor` beside the gateway. Every five
seconds, and at start, it compares the running adapters with `[channels]` and
the bot tokens in `SecretStore`: it starts a channel that is enabled and has a
token, stops one that is disabled or lost its token, and restarts one whose
token or `voice.names` changed. Tokens are compared by hash and never logged.
Adapters live in `sintra-channels` behind cargo features (`telegram`,
`discord`), so the channel port and its adapters never depend on the agent.
They share `GroupAddressing`: private messages are always handed on, group
messages only when they mention the bot, reply to it or call it by a name from
`voice.names`, with the mention or name removed. They also share a member-count
cache (ten minutes, failed lookups not kept) that sets a group reply's
audience; the count is only fetched for senders `acl.toml` resolves. Both
register `COMMAND_MENU` as the platform's native menu at start. A Discord
slash command is deferred and its interaction token stays in the adapter; the
event carries only an opaque `reply_handle`, which the host copies into the
reply so the adapter edits the deferred response. Platform setup is in
[channels.md](channels.md).

`ChannelHost` parses each message with `Command::parse` before the agent.
`/stop`, `/help`, `/start`, `/context`, `/model` and `/status` run at once,
outside the conversation's queue, so `/stop` reaches the turn it is about;
`/clear` and `/btw` queue like messages. `CommandService` holds what the
commands change: a `CancellationToken` per running conversation (a
`TurnGuard` registers it for the turn's lifetime) and the provider each
conversation chose with `/model`, applied with `ProviderChain::preferring`.
The gateway's `ChatService` shares the same instance, so dashboard sessions
get the same commands. Switching the model checks the ACL capability
`command.model`; replies are localized by the principal's locale.

Adapters are built by a `ChannelFactory` per platform; the binary registers one
for each adapter compiled in, and an enabled channel without one reports an
error. Each channel's state (`disabled`, `missing_token`, `starting`,
`connected`, `error`) goes to a `ChannelStatusBoard` that `/api/v1/status`
reads. Ctrl-C stops the gateway, then every adapter.

A running adapter pushes `InboundEvent`s to the `ChannelHost`, which returns at
once:

1. The `Directory` from `acl.toml` resolves `<channel>:<sender>` to a person or
   a guest; anyone else is ignored and logged by account only.
2. A token bucket per principal limits turns: none for the owner, 10 at once
   then one per 6 seconds for people, 3 at once then one per 20 seconds for
   guests. A message over the limit is dropped and logged.
3. The event joins its conversation's queue in arrival order. Turns of one
   conversation run one at a time in that order, and at most 3 wait; later
   ones are dropped and the sender is told once that Sintra is busy. At most
   4 channel turns run at once across all conversations; delivering the reply
   is outside that limit and gives up after 60 seconds.
4. Empty text or more than 4000 characters gets a short reply instead of a turn.
5. The agent runs with `Assurance::Account` and an audience of 1 for a direct
   chat, the member count for a group when known, and an unlimited audience
   otherwise, so every `max_audience` rule denies.
6. History is loaded and saved under `<channel>:<conversation>`; when it cannot
   be read, the turn runs without it and nothing is saved.
7. The reply goes back through the running channel, which splits it at the
   platform limit (Telegram 4096 UTF-16 units, Discord 2000 characters). When every provider
   fails, the person gets "the language model is unavailable" in Russian or
   English and the log gets the error class.

## Flow of one voice turn

1. `songbird` delivers decoded audio per speaker. The voice gateway maps each
   SSRC to a Discord user id, so the speaker is known with `Assurance::Account`.
2. The core downmixes and resamples to 16 kHz mono (`rubato`) and streams
   20 ms frames to `sintra-speech` through the `SpeechPort`. Details:
   [voice.md](voice.md#discord-voice-pipeline).
3. `sintra-speech` runs VAD, keyword spotting and streaming STT, and returns
   `Activity`, `Wake`, `Partial` and `Final` events.
4. `Addressing` decides whether the phrase was meant for Sintra (see listening
   modes below) and strips the name.
5. `FastPath` handles music, volume and transport commands in milliseconds
   without the LLM: "Синтра, включи джаз", "погромче", "следующую".
6. Anything else becomes an `InboundEvent` for the agent. The agent builds the
   prompt, shows the model only tools the `ToolGate` allows, and calls the
   `ProviderChain`.
7. The reply is cut into clauses and sent to `sintra-speech` for synthesis while
   the model is still generating. Audio goes into the room mixer, which ducks
   music under speech.

## Listening modes

Configured once for all rooms in `[voice] listen`; any active mode can trigger.
Per-room modes are planned with the Discord channel.

| Mode | Trigger | Cost |
|---|---|---|
| `addressed` | The name at the start or end of a phrase, matched on the transcript | Needs STT on every phrase |
| `wake` | Keyword spotting on the audio | Cheap; STT starts after the wake word |
| `open` | Every phrase | For one-to-one calls |

Unaddressed speech is dropped as soon as it is classified; transcripts of it are
not kept.

## Identity and access

Every event resolves to a `Principal` with roles and an `Assurance` level:
`Account` (platform user id, including Discord voice), `Voiceprint` (planned) or
`Room` (a speaker that only knows its location).

`acl.toml` lists people with their roles, optional reply language and accounts
(`telegram:<id>`, `discord:<id>`); the `Directory` maps an account to that
person's principal, so one person keeps one id across channels. An optional
`[guests]` table gives unknown senders a role and the id
`guest:<channel>:<id>`; without it they are ignored. Without the file only the
owner reaches the agent: the dashboard and `sintra chat`.

`acl.toml` holds ordered rules: roles × capability globs × minimum assurance ×
confirmation × maximum audience. The first matching rule decides, and no match
means deny. Denied tools are hidden from the model. A weak identity escalates to
an owner confirmation in a direct message. Private memory is not spoken in a room
with more than one listener.

## Music

`SourceRouter` orders sources per request:

- a source named in the phrase ("на радио", "from soundcloud") is the only candidate;
- a genre or mood ("джаз", "some lofi") goes to internet radio first;
- a specific artist or track goes to catalogue sources first.

Sources: radio-browser.info, yt-dlp (SoundCloud, YouTube), local files, and
Spotify through librespot as an opt-in plugin. See [music.md](music.md).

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

Before a turn, when the estimated history (`estimate_messages`: about four
characters per token for ASCII, two and a half for other scripts, plus four
per message) passes `agent.summary_after_tokens`, the chain summarizes the
older messages and keeps the latest `agent.summary_keep_messages` word for
word, from a user message on. The summary becomes one system message at the
start of the history, stored with the session, framed as a record rather than
instructions; tool results are left out of the summarized text because they
may carry untrusted content. History trimming keeps that note. If the
summary fails, the history stays as it was. When the chain reports a context
overflow, the agent drops the older half of the history (the note stays) and
retries the completion once.

The dashboard user (signed in with the gateway token) and `sintra chat` act as
the owner. History between turns goes through the `HistoryStore` port.
`SqliteHistory` keeps one row per conversation (`sessions(key, messages JSON,
updated_at)`) in `sintra.db` (mode 0600 with its WAL files) with WAL and a
busy timeout, runs every query on
Tokio's blocking pool, keeps the last `agent.history_messages` messages of each
conversation starting at a user message, and prunes all but the 500 most recently updated
conversations of each key namespace (`dashboard`, `cli`, each channel). A row that fails to parse is dropped with a warning.
`SessionStore` is the in-memory implementation used in tests.

## Memory and privacy

- Sessions: one per peer in direct messages, one per thread or voice room in
  shared spaces.
- Storage: SQLite (`sintra.db`); conversation history is there now, long-term
  memory with FTS5 and vectors (`sqlite-vec`, only when an embedder is
  configured) is planned.
- Audio lives in RAM ring buffers and is zeroed after use. Nothing is written to
  disk unless a recording is explicitly requested by a principal with the
  `voice.record` capability.

## Performance targets

End of speech to first audio, p50:

| Setup | Target |
|---|---|
| Fast-path command (no LLM), Pi 4 | ≤ 1.0 s to acknowledgement |
| Local STT and TTS on Pi 4, cloud LLM | ≤ 2.0 s |
| Cloud STT, LLM and TTS | ≤ 1.2 s |

Budget and measured model numbers: [voice.md](voice.md).

## Roadmap

| Milestone | Scope |
|---|---|
| M0 | Spikes: DAVE receive with `songbird` on a live channel; Pi 4 benchmark of streaming Zipformer ru/en, Piper ru/en and keyword spotting |
| M1 | Text MVP: Telegram and Discord text, agent loop with streaming, ACL, SQLite memory, arm64 releases |
| M2 | MCP client (`rmcp`), skills with lock file and sandbox, Slack, confirmation buttons |
| M3 | Discord voice: speaker pipelines, fast path, music (radio, yt-dlp), mixer with ducking, barge-in |
| M4 | `sintra-speech` with local STT, TTS and wake word; Pi 4 profile |
| M5 | Spotify plugin, smart speakers (ESPHome satellites) |

M0 and M1 are done. The remaining milestones are folded into phases P1–P9 of the
[picoclaw parity plan](parity/README.md): P1 text agent essentials, P2 ops and CLI,
P3 MCP and skills (M2), P4 voice and music (M3, M4), P5 memory and persona,
P6 workspace tools and sandbox, P7 sub-agents and routing, P8 more channels,
P9 later items including M5.

Decisions behind this design are in [adr/](adr/).
