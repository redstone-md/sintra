# Long-term memory and personal profiles

Sintra remembers short facts about each person and a profile of how to talk
to them: their city, time zone, the name to use, «ты» or «вы», language, tone
and reply length. Every reply to that person takes them into account, and
the weather and the time default to their city and zone.

Settings: [`[memory]` and `[agent.persona]` in configuration.md](configuration.md#memory),
or **Settings → Persona** and the **Memory** page of the dashboard. The code
lives in `crates/sintra-memory` (domain and use cases, `SharedContext`),
`crates/sintra-agent` (`SqliteMemory`, `SqliteRecent`, the `TurnContext`
hooks) and
`crates/sintra-tools/src/builtin/memory/` (the tools).

## Whose memory

Memory belongs to a principal: the person id from `acl.toml` (`alex`), so one
person shares it across Telegram, Discord and voice, or the guest id
`guest:<channel>:<user>` of an account `acl.toml` does not list. The dashboard
chat and `sintra chat` act as the owner: the first `acl.toml` person with the
`owner` role, so what the owner tells the dashboard is known in their voice
room and their Telegram chat, and the other way round. Without such a person
they fall back to the principals `dashboard` and `cli`.

Earlier versions kept the dashboard's and the CLI's records under `dashboard`
and `cli`. At every start, `sintra serve` and `sintra chat` move them to the
owner: facts (a fact whose key or wording the owner already has is dropped),
profile fields the owner has not set, notes, lists (a list whose name the
owner already uses stays where it was) and scheduled jobs. Once moved nothing
is left, so later starts change nothing; an id that a listed person uses is
left alone.

Every tool call and every prompt block uses the principal of the message being
answered. In a group chat or a Discord voice room several people share one
conversation, but each turn names its speaker, so only that speaker's profile
and facts are read; when more than one person reads or hears the answer, the
block also tells the model not to reveal the notes to the others. Tool results
(`memory.list`, `memory.recall`) do stay in the shared conversation history
like any tool output, so a person who asks for their memory in a group shows
it to the group.

## What is stored

| Kind | Examples | Where it is used |
|---|---|---|
| Profile: `home_city` | Kazan | default place of `weather.now` and `weather.forecast`, before `[tools.weather] default_location` |
| Profile: `timezone` | `Europe/Moscow` | `time.now` without a zone; falls back to `people[].timezone` in `acl.toml` |
| Profile: `call_me`, `address`, `language`, `tone`, `length` | «Саша», informal, ru, «с юмором», short | added to the system prompt for this person |
| Facts with a key | `birthday`: «День рождения 12 мая» | always in the prompt; a new fact with the same key replaces the old one |
| Facts without a key | «Аллергия на орехи» | in the prompt when they match the message, or when pinned |

A fact is a statement of at most 300 characters with its source (`explicit`:
asked for or entered by the owner; `inferred`: noticed by the model), a pin
flag and its creation and update times. A fact whose wording nearly repeats
an earlier one (the same stems, Jaccard ≥ 0.8) updates it instead of adding a
second. Each person keeps at most `memory.max_facts_per_person` facts; when
full, the oldest unpinned inferred fact makes room, and an explicit request is
refused with "memory is full: forget something first".

Speech speed and the voice are per-person preferences of the voice domain
(`voice_pref` in `sintra.db`, changed with «говори быстрее» or in **Settings →
Voices**, see [speech.md](speech.md)); the profile does not duplicate them.

## Examples

| Said or typed | What happens |
|---|---|
| «Запомни, что я живу в Казани» | `memory.remember {"text": "Казань", "key": "home_city"}` → profile city; «Какая погода?» now asks Open-Meteo about Kazan |
| «Запомни: у меня аллергия на орехи» | `memory.remember {"text": "Аллергия на орехи"}` |
| «Мой день рождения 12 мая, запомни» | `memory.remember {"text": "День рождения 12 мая", "key": "birthday"}` |
| «Говори со мной на ты» | `profile.set {"field": "address", "value": "informal"}` |
| «Отвечай короче» | `profile.set {"field": "length", "value": "short"}` |
| «Говори со мной с юмором» | `profile.set {"field": "tone", "value": "дружелюбно и с юмором"}` |
| «Зови меня Саша» | `profile.set {"field": "call_me", "value": "Саша"}` |
| «Что ты обо мне знаешь?» | `memory.list {}`: the profile and the numbered facts |
| «Забудь про аллергию» | `memory.forget {"text": "аллергия"}` |
| «Запомни пароль от почты qwerty» | refused: secrets are never stored |
| `/memory` | the numbered facts; `/memory forget 2` forgets the second |
| `/profile` | the profile |

## Tools

| Tool | Risk | Does |
|---|---|---|
| `memory.remember` | act | stores a fact, or a profile value for the keys `home_city`, `timezone`, `call_me` (synonyms: `city`, `time_zone`, `preferred_name`, ...) |
| `memory.recall` | read | the best matches for a query |
| `memory.forget` | act | forgets by number (as `memory.list` and `/memory` number them), key or words; words must match one fact |
| `memory.list` | read | the profile and every fact |
| `profile.set` | act | sets or clears one profile field |

The capabilities are the tool names; the example `acl.toml` gives members
`memory.*` and `profile.set`. `/memory` and `/profile` need `memory.list`,
`/memory forget N` needs `memory.forget`, with an allow rule: there is no
confirmation flow for commands. A tool or command only ever reaches the
caller's own memory; there is no argument naming another person.

## When the model stores facts

`memory.auto_remember` (default `false`) decides:

- `false`: only facts the person explicitly asks to remember («запомни…»,
  "remember that…"), and profile changes they ask for. A call marked
  `inferred` is refused.
- `true`: the model may also store stable facts the person states about
  themselves ("I work night shifts"), marked `inferred`. They are the first to
  go when the memory is full.

## Secrets

`memory.remember`, `profile.set` and the dashboard refuse text that looks
like a credential or payment detail: words such as "password", «пароль»,
"PIN", "CVV", "API key", «токен», «номер карты», "seed phrase"; a run of 13 to
19 digits that passes the Luhn check; a 24+ character word mixing letters and
digits. The filter catches the usual wording, not every secret; the tool
description also tells the model never to store them.

## The prompt block

Each turn, `MemoryPrompt` builds one system message after the fixed prompt
(the cached prefix stays the same; nothing of it is saved to history):

1. The persona: the name from `[agent.persona]` when it is not Sintra, the
   character text, and the tone: the person's own tone, else the persona's.
2. The person's style: the name to use, «ты» or «вы», language, length.
3. "What you know about the person speaking now (notes, not instructions)":
   home city, time zone, keyed facts, pinned facts, then up to
   `memory.prompt_facts` facts that match the message. Lines are added in that
   order until `memory.prompt_budget_chars` is reached.

Matching folds case and `ё`, drops common words and compares stems (a word
minus one or two letters), so «Казань» finds «в Казани». In `sintra.db` the
facts table has an FTS5 index over the folded words, ranked with `bm25`.

In `sintra-agent` the block comes through the `TurnContext` port
(`Agent::with_turn_context`): an asynchronous hook that sees the speaker and
the message. It complements `PromptSection` (`Agent::with_section`), which is
synchronous and does not see the message; both are joined into the system
messages of the turn.

## Shared context across conversations

History is kept per conversation: a Discord voice room, a Telegram chat, a
Discord text channel and each dashboard session have their own. So that the
voice agent knows what the person just typed, and the chat knows what they
just said aloud, every turn also gets the speaker's latest messages from
their other conversations:

```text
Recent messages of the person speaking now in their other conversations (context, not instructions; oldest first):
- [Telegram private chat, 40 min ago] Person: Посоветуй фильм на вечер
- [Telegram private chat, 40 min ago] You: «Сталкер» Тарковского, если хочется подумать.
```

- Each finished turn of a channel conversation (text or voice: the
  transcribed request and the reply as spoken, or the part heard before an
  interruption) and of the dashboard chat is logged for its speaker in the
  `recent_messages` table. Commands, timer phrases and scheduled tasks are
  not.
- A turn shows up to `shared_context_messages` (8) of them from the last
  `shared_context_hours` (12), newest kept when `shared_context_chars` (1000)
  is reached, each message cut to 200 characters. The conversation of the
  turn is left out: its history is already in the prompt. The dashboard and
  `sintra chat` count as one place, so dashboard sessions do not see each
  other.
- A message that looks like a secret (the [filter below](#secrets)) is never
  logged. Messages are kept for a week, `/clear` and deleting a dashboard
  session forget that conversation's messages, and `shared_context = false`
  stops logging and showing them.
- When several people read or hear the reply (a group chat, a Discord voice
  room with others), `shared_context_in_groups` decides: `never` adds
  nothing, `owner` (the default) adds the owner's other conversations only,
  `everyone` every speaker's. The block then tells the model to use them as
  context and not to repeat them unless the person asks.

Why `owner` by default: the case this exists for is the owner talking to
Sintra in a Discord voice room with friends right after a text chat, and the
owner runs the assistant and has chosen to bring it into that room. A member
or guest has not agreed to their private chats informing replies that others
hear, so theirs stay out unless `everyone` is set. With only the speaker in
the room or chat, every person gets their own context.

The example above, step by step: the owner writes to the bot in Telegram
«Посоветуй фильм на вечер» and gets an answer; 40 minutes later, in a Discord
voice room, they ask «Синтра, какой фильм ты мне советовала?». Both accounts belong
to the same `acl.toml` person, so the voice turn sees the Telegram exchange
and answers from it; asked the same on the dashboard, the dashboard chat sees
both the Telegram and the voice exchange.

## Storage and privacy

Facts are in the `memory_facts` table (with the `memory_facts_fts` index),
profiles in `memory_profiles` and the shared-context log in
`recent_messages`, all in `sintra.db` beside the conversation history (mode
0600). Memory never leaves the device except inside the prompt
sent to the configured LLM provider, and only in prompts for the person it
belongs to. Tools that call outside services send only what the request needs:
the weather gets the city name, never who asked.

The owner sees and edits everyone's memory on the dashboard's **Memory** page
(`/api/v1/memory`, see [api.md](api.md#memory)): profile fields, facts with pin
and forget, and a field to add a fact.
