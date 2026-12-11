# Gateway API

`sintra serve` exposes a JSON API under `/api/v1` for the web dashboard. Every
request needs `Authorization: Bearer <SINTRA_GATEWAY_TOKEN>`. Errors are
`{"error": "<message>"}` with the HTTP status below. Request bodies are limited
to 64 KiB.

| Method and path | Purpose |
|---|---|
| `GET /healthz` | Liveness, no token: `ok` |
| `GET /api/v1/status` | Name, version, profile, uptime, channel states |
| `GET /api/v1/config` | The configuration, without secret values |
| `PUT /api/v1/config` | Validate, save and apply a new configuration |
| `PUT /api/v1/secrets/{name}` | Store a provider key or bot token in the secrets file |
| `DELETE /api/v1/secrets/{name}` | Remove a key from the secrets file |
| `GET /api/v1/catalog/presets` | Ready-made provider presets |
| `GET /api/v1/catalog/presets/{id}/models` | Models of a preset from models.dev |
| `POST /api/v1/parse` | How Sintra understands a phrase |
| `POST /api/v1/chat` | Talk to the agent: LLM chain and tools |
| `DELETE /api/v1/chat/{session}` | Forget a chat session |
| `POST /api/v1/providers/test` | Send a short prompt to one provider |
| `GET /api/v1/speech/voices` | Speech voices, installed or not, and the defaults |
| `PUT /api/v1/speech/voices/settings` | Default voice per language and speaking rate |
| `POST /api/v1/speech/voices/{name}/download` | Download a voice in the background |
| `GET /api/v1/speech/voices/{name}/preview` | A WAV of the voice saying a sample sentence |
| `GET /api/v1/speech/recognition` | Who gives final transcripts, and whether `NVIDIA_API_KEY` is set |
| `PUT /api/v1/speech/recognition` | Local or NVIDIA final transcripts, language and time limit |
| `GET /api/v1/schedule` | Timers, alarms, reminders and agent tasks of everyone |
| `DELETE /api/v1/schedule/{id}` | Cancel one scheduled job |
| `GET /api/v1/watches` | Watches the agent set, of everyone |
| `DELETE /api/v1/watches/{id}` | Stop one watch |
| `GET /api/v1/browser` | The built-in browser: on, running, every tab |
| `POST /api/v1/browser/tabs` | Open a page in a new dashboard tab |
| `DELETE /api/v1/browser/tabs/{id}` | Close a tab |
| `GET /api/v1/browser/tabs/{id}/screenshot` | A JPEG of the tab's viewport for the live view |
| `POST /api/v1/browser/tabs/{id}/input` | Click, type, press a key or scroll in a tab |
| `GET /api/v1/memory/people` | People from `acl.toml` and anyone with stored memory |
| `GET /api/v1/memory/people/{id}` | One person's profile and facts |
| `PUT /api/v1/memory/people/{id}/profile` | Replace a person's profile |
| `POST /api/v1/memory/people/{id}/facts` | Add a fact for a person |
| `PUT /api/v1/memory/people/{id}/facts/{fact}` | Pin or unpin a fact |
| `DELETE /api/v1/memory/people/{id}/facts/{fact}` | Forget a fact |
| `GET /api/v1/mcp` | MCP servers with status, tools and secret references |
| `PUT /api/v1/mcp/servers/{name}` | Add, replace or rename an MCP server |
| `DELETE /api/v1/mcp/servers/{name}` | Remove an MCP server |
| `POST /api/v1/mcp/test` | Connect to an MCP entry once and list its tools |
| `GET /api/v1/skills` | Workspace, installed and builtin skills |
| `POST /api/v1/skills` | Create a workspace skill |
| `GET /api/v1/skills/{name}` | One skill with its instructions |
| `PUT /api/v1/skills/{name}` | Save or rename a workspace skill |
| `POST /api/v1/skills/{name}/copy` | Copy any skill into the workspace |
| `POST /api/v1/skills/install` | Preview or install a skill from GitHub |
| `DELETE /api/v1/skills/{name}` | Delete a workspace skill or remove an installed one |
| `GET /api/v1/skills/active` | Skills switched on, by conversation |
| `POST /api/v1/skills/active/deactivate` | Switch a skill, or all, off in one conversation |
| `GET /api/v1/users` | People, guests, role names and unlisted accounts of `acl.toml` |
| `POST /api/v1/users/people` | Add a person |
| `PUT /api/v1/users/people/{id}` | Change a person's name, roles, accounts, language or time zone |
| `DELETE /api/v1/users/people/{id}` | Remove a person |
| `PUT /api/v1/users/guests` | Answer unknown senders with roles, or `null` to ignore them |
| `POST /api/v1/users/reload` | Apply `acl.toml` as it is on disk |
| `DELETE /api/v1/users/unknown/{account}` | Drop an account from the unlisted list |
| `GET /api/v1/users/roles` | Rules and the tools each role gets |
| `PUT /api/v1/users/roles` | Replace the rules |
| `GET /api/v1/sounds` | The soundpad: folder, length cap, whether Freesound is set up, sounds |
| `GET /api/v1/sounds/search?q=` | Local matches and internet results |
| `POST /api/v1/sounds/fetch` | Download a search result, a link or the best match of a query |
| `POST /api/v1/sounds/seed` | Download the starter pack |
| `POST /api/v1/sounds/upload?name=&ext=` | Add the request body as a sound, up to 5 MB |
| `PUT /api/v1/sounds/{id}` | Rename a sound, set its aliases and tags |
| `DELETE /api/v1/sounds/{id}` | Remove a sound and its file |
| `GET /api/v1/sounds/{id}/audio` | The stored file, with its audio type |

## Status

`GET /api/v1/status` returns:

```json
{
  "name": "sintra",
  "version": "0.1.0",
  "profile": "pi4",
  "uptime_secs": 3600,
  "channels": [
    { "id": "telegram", "enabled": true, "state": "connected", "detail": null },
    { "id": "discord", "enabled": true, "state": "error", "detail": "this build has no discord adapter" }
  ],
  "mcp": [
    { "name": "files", "transport": "stdio", "state": "connected", "hidden": false,
      "deferred": false, "tools": 11, "last_error": null, "retry_in_secs": null }
  ]
}
```

- `channels[].state`: `disabled`, `missing_token` (enabled, but
  `TELEGRAM_BOT_TOKEN` or `DISCORD_BOT_TOKEN` is not set), `starting`,
  `connected` or `error`.
- `channels[].detail`: why the channel is in `error`, otherwise `null`. It
  never contains the token.
- The list follows the configuration within five seconds of a change.
- `mcp`: one entry per `[[mcp.servers]]` entry, as in [MCP](#mcp) `status`.

## Configuration

`GET /api/v1/config` returns:

```json
{
  "path": "/etc/sintra/sintra.toml",
  "profile": "pi4",
  "llm": {
    "providers": [
      {
        "name": "groq",
        "preset": "groq",
        "kind": "openai-compatible",
        "base_url": "https://api.groq.com/openai/v1",
        "model": "openai/gpt-oss-120b",
        "api_key_env": "GROQ_API_KEY",
        "context_window": null,
        "key_source": "file"
      }
    ]
  },
  "agent": {
    "max_tool_rounds": 6,
    "history_messages": 40,
    "context_budget": "auto",
    "context_percent": 50,
    "default_context_window": 32768,
    "soft_compact_percent": 75,
    "summary_keep_messages": 10,
    "active_skills_chars": 6000
  },
  "voice": { "listen": ["wake", "addressed"], "names": [], "volume_ceiling": 100, "restore": true, "restore_max_age_minutes": 360, "follow_up_seconds": 8, "follow_up_scope": "speaker", "chat_idle_minutes": 3, "barge_in_scope": "anyone", "barge_in_ms": 300, "expressive": true, "expressive_sounds": true },
  "music": { "sources": ["radio", "soundcloud", "youtube", "local"] },
  "scheduler": { "enabled": true, "grace_seconds": 300, "max_jobs_per_person": 50 },
  "channels": {
    "telegram": { "enabled": true, "token_name": "TELEGRAM_BOT_TOKEN", "token_source": "file" },
    "discord": { "enabled": false, "token_name": "DISCORD_BOT_TOKEN", "token_source": null }
  },
  "tools": {
    "groups": ["web", "weather", "calc", "notes", "clock"],
    "web": {
      "search_providers": ["searxng", "brave", "tavily", "duckduckgo"],
      "brave_keys": ["BRAVE_API_KEY"],
      "tavily_keys": ["TAVILY_API_KEY"],
      "max_results": 5,
      "fetch_max_bytes": 2000000,
      "fetch_max_chars": 4000,
      "timeout_secs": 15
    },
    "weather": { "default_location": "Moscow" },
    "key_sources": { "BRAVE_API_KEY": "file", "TAVILY_API_KEY": null }
  },
  "browser": { "engine": "chrome" },
  "lichess": { "enabled": false, "token_name": "LICHESS_TOKEN", "token_source": null }
}
```

- `profile`: `pi4`, `pi5`, `desktop`, `server` or `auto` (as configured; the engine resolves `auto` when it starts).
- `kind`: `openai-compatible` or `anthropic`.
- `lichess`: read-only; `[lichess]` is kept from the file on save. The token
  is stored through `/secrets` under `token_name`.
- `preset`: the catalogue preset the provider was created from, or `null`.
- `api_key_env`: name of the key, or `null` for keyless endpoints.
- `key_source`: `env` (process environment, wins), `file` (secrets file) or
  `null` (no key found).
- `listen`: any of `wake`, `addressed`, `open`, no repeats.
- `names`: empty means the built-in spellings (синтра, сентра, sintra, cintra, centra).
- `volume_ceiling`: 0 to 150.
- `restore_max_age_minutes`: 1 to 10080.
- `follow_up_seconds`: 0 to 60; `follow_up_scope`: `speaker` or `room`.
- `chat_idle_minutes`: 1 to 60.
- `barge_in_scope`: `answered` or `anyone`; `barge_in_ms`: 100 to 2000.
- `expressive`, `expressive_sounds`: booleans; `soundpad_dir` and
  `soundpad_max_seconds` are kept from the file.
- `agent`: the `[agent]` section with the ranges in
  [configuration.md](configuration.md#agent); `PUT` may omit it to reset the
  defaults.
- `sources`: any of `radio`, `spotify`, `soundcloud`, `youtube`, `local`, `url`.
- `tools`: the `[tools]` section with the ranges in
  [configuration.md](configuration.md#tools); `searxng_url` and
  `default_location` are present only when set. `key_sources` maps every
  configured search key name to `env`, `file` or `null`, never to a value.
  `PUT` takes `tools` without `key_sources` and may omit it to reset the
  defaults.
- `scheduler`: the `[scheduler]` section with the ranges in
  [configuration.md](configuration.md#scheduler); `timezone` is present only
  when set. `PUT` may omit the section to reset the defaults.
- `browser`: `engine` of `[browser]`, `chrome` or `firefox`; the rest of the
  section is kept from the file, and the change applies at the next start.
  `PUT` may omit it to reset the default, `chrome`; `firefox` with `cdp_url`
  set in the file is 422.
- `channels`: which chat platforms to connect. Tokens are secrets and are not
  part of the configuration: `token_name` is the fixed name to store the token
  under, `token_source` is `env`, `file` or `null` like `key_source`.

`PUT /api/v1/config` takes the same object without `path`, `key_source`,
`token_name`, `token_source` and `tools.key_sources`, and
`preset`, `api_key_env` may be omitted. Unknown keys are rejected. On success it
writes `sintra.toml` atomically (comments in the file are not kept) and returns
the new view; the phrase playground uses the new names at once. Errors: 422
with the validation message, for example
`{"error": "invalid config: groq: model is empty"}`.

## Secrets

Keys are never returned by the API. `PUT /api/v1/secrets/{name}` with
`{"value": "..."}` stores the key in the secrets file next to the configuration
(`sintra.secrets.toml`, mode 0600) and returns 204. `DELETE` removes it and
returns 204. A process environment variable with the same name takes precedence
over the file. `name` must match `^[A-Z][A-Z0-9_]{1,63}$` and must not start with `SINTRA_`;
otherwise 400. Bot tokens are stored the same way under
`TELEGRAM_BOT_TOKEN` and `DISCORD_BOT_TOKEN`. `api_key_env` follows the same
rule and also refuses the bot token names, so no provider can send a token to
its URL. An empty value is 400.

## Catalogue

`GET /api/v1/catalog/presets` returns:

```json
{
  "presets": [
    {
      "id": "groq",
      "name": "Groq",
      "kind": "openai-compatible",
      "base_url": "https://api.groq.com/openai/v1",
      "api_key_env": "GROQ_API_KEY",
      "models_dev": "groq",
      "free_tier": true,
      "local": false,
      "signup_url": "https://console.groq.com/keys",
      "default_model": "openai/gpt-oss-120b"
    }
  ]
}
```

`GET /api/v1/catalog/presets/{id}/models` returns the preset's models from
[models.dev](https://models.dev), fetched by the gateway and cached for six
hours:

```json
{
  "source": "models.dev",
  "fetched_at": 1796797877,
  "models": [
    {
      "id": "openai/gpt-oss-120b",
      "name": "GPT OSS 120B",
      "family": "gpt-oss",
      "tool_call": true,
      "reasoning": true,
      "attachment": false,
      "input": ["text"],
      "output": ["text"],
      "context": 131072,
      "output_limit": 65536,
      "cost_input": 0.15,
      "cost_output": 0.6,
      "free": false,
      "open_weights": true,
      "status": null,
      "knowledge": "2024-06",
      "release_date": "2025-08-05"
    }
  ]
}
```

- Costs are US dollars per million tokens; `null` when unknown. `free` is true
  when both costs are zero.
- `status` is `null`, `alpha`, `beta` or `deprecated`.
- Models are sorted newest first.
- A preset without a models.dev entry (Ollama, llama.cpp, vLLM) returns
  `"source": "none"`, `"fetched_at": null` and no models; type the model id
  by hand.
- Unknown preset: 404. models.dev unreachable and nothing cached: 502.

## Chat

`POST /api/v1/chat` runs one agent turn as the owner (role `owner`, account
assurance) with the saved LLM chain and the built-in tools:

```json
{ "session": "optional id from an earlier reply", "message": "Который час?" }
```

```json
{
  "session": "3f1c0e7e2b9a4d51",
  "reply": "Сейчас 14:05.",
  "provider": "groq",
  "model": "openai/gpt-oss-120b",
  "usage": { "input_tokens": 412, "output_tokens": 18 },
  "steps": [
    {
      "tool": "time.now",
      "arguments": {},
      "output": "2026-12-09T14:05:12+03:00[Europe/Moscow]",
      "status": "ok"
    }
  ],
  "elapsed_ms": 1840
}
```

- `session`: omit to start a new one. Sessions are stored in the SQLite
  database (`--db`, default `sintra.db`) under `dashboard:<session>` and
  survive a restart: the last 40 messages each, at most 500 dashboard
  conversations; channel chats have their own limit and never push them out.
- `message`: 1 to 4000 characters, otherwise 400.
- `usage`: `null` when the provider does not report it.
- `steps[].status`: `ok`, `error`, `denied` (the ACL forbids it) or
  `needs_confirmation` (allowed only after a confirmation the dashboard cannot
  give yet).
- Every provider failed: 503 with the last provider error.
- The history database cannot be read: 500.
- A message starting with a [command](channels.md#commands) (`/help`,
  `/clear`, `/stop`, `/context`, `/btw`, `/model`, `/status`) is answered by
  Sintra itself: `reply` holds the answer, `provider` and `model` are empty,
  `usage` is `null` and `steps` is empty; `/btw` returns a normal agent reply
  that is not saved. Other `/words` go to the agent.
- A turn cancelled by `/stop` in the same session returns 409
  `{"error":"the turn was stopped"}` and saves nothing.

`DELETE /api/v1/chat/{session}` returns 204, also for an unknown session; 500
when the database cannot be written.

## Schedule

`GET /api/v1/schedule` returns every job of every person, the dashboard's
token acting as the owner ([scheduler.md](scheduler.md)):

```json
{
  "enabled": true,
  "jobs": [
    {
      "id": 7,
      "kind": "reminder",
      "detail": "позвонить маме",
      "owner": "alex",
      "recipient": "alex",
      "state": "active",
      "next_run": "2026-12-11T09:00:00+03:00[Europe/Moscow]",
      "last_run": null,
      "created_at": "2026-12-10T20:15:04+03:00[Europe/Moscow]",
      "zone": "Europe/Moscow",
      "repeats": false,
      "repeat": null,
      "deliver_to": "here"
    }
  ]
}
```

- `enabled`: `[scheduler] enabled`; when `false` nothing fires.
- `kind`: `timer`, `alarm`, `reminder` or `task`.
- `detail`: the reminder text, task prompt, timer name or alarm label, or `null`.
- `state`: `active`, `done`, `missed` or `cancelled`. Finished jobs are listed
  for 7 days.
- Times are RFC 3339 in the job's zone, followed by the zone name in brackets.
- `repeat`: the cron pattern, `every <n>s` or `null` for a one-shot job.
- `deliver_to`: `here`, `dm`, `voice`, `telegram` or `discord`.

`DELETE /api/v1/schedule/{id}` cancels an active job and returns it as in the
list. Errors: 404 for an unknown id or a job that is no longer active, 500
when `sintra.db` cannot be written.

## Watches

`GET /api/v1/watches` returns every watch of every person ([watch.md](watch.md)):

```json
{
  "enabled": true,
  "watches": [
    {
      "id": 3,
      "label": "chess board",
      "url": "https://chess.yuki-lab.com/api/rooms/FW5UVP95UJ/state",
      "tab": null,
      "extract": "json",
      "path": "/match/moves",
      "headers": ["authorization"],
      "instruction": "we play chess, I am black; make my move and say it",
      "owner": "alex",
      "channel": "discord",
      "voice": true,
      "state": "active",
      "every_seconds": 10,
      "created_at": "2026-12-10T19:11:11Z",
      "expires_at": "2026-12-10T21:11:11Z",
      "last_check": "2026-12-10T19:14:01Z",
      "last_change": "2026-12-10T19:13:51Z",
      "changes": 4,
      "failures": 0,
      "last_error": null
    }
  ]
}
```

- `enabled`: `[watch] enabled`; when `false` nothing is checked.
- `url` has no query and `headers` only names: tokens never leave the host.
- `extract`: `text`, `json`, `css` or `regex`, with its `path`.
- `tab`: the built-in browser's tab the watch reads instead of fetching `url`,
  or `null`.
- `channel` and `voice`: where its turns run; `channel` is `null` for a watch
  made from the dashboard or the CLI.
- `state`: `active`, `expired`, `failed` or `cancelled`. Ended watches are
  listed for 7 days. Times are RFC 3339 in UTC.

`DELETE /api/v1/watches/{id}` stops an active watch and returns it as in the
list; 404 for an unknown id or a watch that is no longer active.

## Browser

`GET /api/v1/browser` returns the built-in browser ([browser.md](browser.md)):

```json
{
  "enabled": true,
  "engine": "chrome",
  "running": true,
  "headless": true,
  "max_tabs": 4,
  "tabs": [
    {
      "id": "t1",
      "owner": "discord:123456789",
      "title": "Room ABC",
      "url": "https://game.example/room/ABC",
      "idle_seconds": 12
    }
  ]
}
```

- `enabled`: `[browser] enabled`; when `false` the other endpoints answer 503.
- `engine`: `[browser] engine`, `chrome` or `firefox`.
- `running`: whether the browser runs; it starts with the first tab.
- `headless`: `false` for a headed or an attached browser.
- `owner`: the conversation the tab belongs to; `dashboard` for tabs opened
  here.

`POST /api/v1/browser/tabs` with `{"url": "https://…"}` opens the page in a
new `dashboard` tab and returns the same view. The navigation policy applies:
403 for a blocked or private address, 409 when `max_tabs` are open, 503 when
the browser or geckodriver is not installed, 502 when the browser cannot
start.

`DELETE /api/v1/browser/tabs/{id}` closes any tab: 204, or 404.

`GET /api/v1/browser/tabs/{id}/screenshot` returns `image/jpeg` of the
viewport with `Cache-Control: no-store`.

`POST /api/v1/browser/tabs/{id}/input` sends the owner's input to the tab and
answers 204:

```json
{"kind": "click", "x": 0.42, "y": 0.61}
{"kind": "type", "text": "hello"}
{"kind": "key", "key": "Enter"}
{"kind": "scroll", "dy": 400}
```

`x` and `y` are fractions of the frame (0 to 1), so the dashboard need not
know the viewport size. `type` inserts text into the focused field (at most
2,000 characters); `key` takes names such as `Enter`, `Tab`, `Escape`,
`Backspace`, `ArrowUp`; `dy` is in CSS pixels, positive down. 400 for invalid
input, 404 for an unknown tab.

## Memory

The owner, holding the gateway token, reads and edits every person's
long-term memory ([memory.md](memory.md)). `{id}` is a principal id such as
`alex` or `guest:telegram:42`, URL-encoded.

`GET /api/v1/memory/people`:

```json
{
  "enabled": true,
  "people": [
    { "id": "alex", "facts": 3, "has_profile": true, "listed": true },
    { "id": "guest:telegram:42", "facts": 1, "has_profile": false, "listed": false }
  ]
}
```

People listed in `acl.toml` come first, then everyone else with something
stored. `GET /api/v1/memory/people/{id}`:

```json
{
  "id": "alex",
  "profile": {
    "home_city": "Казань", "timezone": null, "call_me": "Саша", "address": "informal",
    "language": null, "tone": "дружелюбно и с юмором", "length": "short"
  },
  "acl_timezone": "Europe/Moscow",
  "facts": [
    {
      "id": 12, "key": "birthday", "text": "День рождения 12 мая", "source": "explicit",
      "pinned": false, "created_at": 1765390000000, "updated_at": 1765390000000
    }
  ]
}
```

- `address`: `informal` or `formal`; `language`: `ru` or `en`; `length`:
  `short`, `normal` or `detailed`; `null` falls back to the assistant-wide setting.
- `acl_timezone`: `people[].timezone` from `acl.toml`, used while `timezone` is `null`.
- Times are milliseconds since the Unix epoch; `source` is `explicit` or `inferred`.

`PUT .../profile` takes the profile object and returns it as saved; an unknown
time zone, a value over 100 characters or one that looks like a secret is 422.
`POST .../facts` takes `{"text": "...", "key": "birthday"}` (`key` optional; a
profile key such as `home_city` sets the profile) and returns the person's
memory; a secret or a full memory is 422. `PUT .../facts/{fact}` takes
`{"pinned": true}` and returns the fact. `DELETE .../facts/{fact}` answers 204,
or 422 when the person has no such fact. Storage failures are 500.

## Metrics

Load and latency measured in memory ([metrics.md](metrics.md)). All answer
404 when `[metrics] enabled = false`.

`GET /api/v1/metrics/series?names=llm.,process.cpu&window=15m` returns
series as points over a window:

```json
{
  "window": "15m",
  "now": 1796980161,
  "series": [
    {
      "name": "llm.first_token_ms",
      "labels": { "provider": "groq", "model": "openai/gpt-oss-120b" },
      "kind": "histogram",
      "step": 10,
      "points": [{ "t": 1796980150, "n": 3, "p50": 640, "p90": 910, "p99": 910, "sum": 2110 }]
    }
  ]
}
```

- `names`: comma-separated, at most 64; a name ending in `.` selects a
  family (`llm.`). Omit for every series.
- `window`: `15m` (default), `1h` or `24h`; anything else is 400.
- `step`: bucket length in seconds; at most 180 points per series.
- Points carry `v` and `max` for gauges (mean and peak of the bucket), `v`
  for counters (the bucket's increase), and `n`, `p50`, `p90`, `p99`, `sum`
  for histograms. Empty fields are left out.

`GET /api/v1/metrics/summary?window=1h` returns each series as one point
over the whole window, with `total` (last gauge value, or the count since
start) and, for histograms, `total_sum`.

`GET /api/v1/metrics/live` returns the live snapshot: turns in progress with
their stage, open voice rooms with who is talking and whether music plays,
and the last 30 finished turns with their waterfalls (`spans` with `stage`,
`label`, `start_ms`, `ms` and, for an LLM call, `mark_ms` at the first
token).

`GET /api/v1/metrics/stream?names=…&window=15m` is a server-sent event
stream with the bearer header (read it with `fetch`; `EventSource` cannot
send the header):

- `snapshot`: the live snapshot, sent first;
- `activity`: one typed event (`stage`, `turn`, `room`, `speaking`, `music`,
  `fallback`, `job`, `error`), as it happens;
- `tick`: every second, `{ "t": …, "series": [...] }` with the last two
  buckets of each selected series;
- a keep-alive comment every 15 seconds.

Events carry ids, stage, provider, model and tool names, display names and
durations only, never message text or transcripts.

`GET /metrics` (outside `/api/v1`) serves the Prometheus text format when
`[metrics] prometheus = true`, behind the same token; otherwise 404.

## Provider test

`POST /api/v1/providers/test` takes one provider as in `PUT /config`, saved or
not, looks its key up like the chain does, and asks for a one-word reply:

```json
{ "ok": true, "latency_ms": 640, "reply": "OK", "error": null }
```

```json
{
  "ok": false,
  "latency_ms": 210,
  "reply": null,
  "error": { "kind": "misconfigured", "message": "HTTP 401: invalid api key" }
}
```

`error.kind` is `rate_limited`, `unavailable` (network, timeout, 5xx),
`misconfigured` (401, 403, 404, or a missing key), `billing` (402, an empty
balance or exhausted paid quota), `context_overflow` (the prompt does not fit
the model) or `rejected` (400, 422). The status is 200 either way; 422 only when the provider object itself
is invalid.

## ChatGPT sign-in

Signs the account of a `chatgpt` provider in with a device code (see
[chatgpt.md](chatgpt.md)). Tokens and the account id are never returned.

`GET /api/v1/auth/chatgpt`:

```json
{ "account": { "email": "me@example.com", "plan": "plus", "expires_at": 1797000000 }, "pending": false }
```

`account` is `null` when nobody is signed in; `pending` is true while a device
sign-in waits for the user. `DELETE /api/v1/auth/chatgpt` signs out and returns
204.

`POST /api/v1/auth/chatgpt/device` starts a device sign-in, replacing one in
progress:

```json
{
  "verification_url": "https://auth.openai.com/codex/device",
  "user_code": "ABCD-1234",
  "interval_secs": 5,
  "expires_in_secs": 900
}
```

`GET /api/v1/auth/chatgpt/device` reports `state`: `idle`, `pending`,
`signed_in` (with `account`) or `expired`. The gateway asks auth.openai.com at
most once per interval, however often it is polled. 502 when auth.openai.com
cannot be reached or refuses, 500 when the auth file cannot be written.

## Voices

The Piper voices of `sintra-speech` ([speech.md](speech.md#voices)).

`GET /api/v1/speech/voices`:

```json
{
  "models_dir": "/home/pi/.local/share/sintra/models",
  "defaults": { "ru": "piper-ru-irina" },
  "rate": 100,
  "voices": [
    {
      "name": "piper-ru-irina", "locale": "ru", "speaker": "Irina", "region": "RU",
      "gender": "female", "quality": "medium", "size": 67153308,
      "licence": "MIT voice, dataset licence not stated", "commercial": false,
      "installed": true, "default": true, "download": { "state": "idle" }
    }
  ]
}
```

`defaults` holds what `[speech] tts` sets; a language without an entry uses
the profile default, which `default: true` marks. `commercial: false` means
the training data's licence forbids commercial use or does not say.
`download.state` is `idle`, `running` with `progress` from 0 to 1 (1 while the
archive is checked and unpacked), or `failed` with `error`.

`POST /api/v1/speech/voices/{name}/download` returns 202 and runs
`sintra-speech models download <name>` in the background, which refuses an
archive whose SHA-256 differs from the pinned one. Poll the list for progress;
a second request while one runs is ignored. 404 for a name not in the catalog.

`GET /api/v1/speech/voices/{name}/preview?rate=120` returns `audio/wav`: the
voice saying a sample sentence in its language at `rate` percent (50-200,
default `[speech] tts_rate`). It runs `sintra-speech say` in a short-lived
process, one preview at a time, so it works while the engine is stopped and
never unloads a voice the engine uses; on a Pi 4 the first audio takes a few
seconds. 503 when the voice is not installed or the engine cannot run.

`PUT /api/v1/speech/voices/settings` saves `[speech] tts` and `tts_rate`:

```json
{ "defaults": { "ru": "piper-ru-irina", "en": "piper-en-kristin" }, "rate": 110 }
```

It answers with the list. 422 when a voice does not speak the language it is
set for or the rate is outside 50-200. The engine reads the new defaults at
its next start; choices people made by voice are kept.

## Speech recognition

`GET /api/v1/speech/recognition`:

```json
{
  "final_recognizer": "local",
  "language": "locale",
  "timeout_ms": 2500,
  "endpoint": "https://grpc.nvcf.nvidia.com:443",
  "key_name": "NVIDIA_API_KEY",
  "key_source": null
}
```

`key_source` is `env`, `file` or `null`; the key is stored with
`PUT /api/v1/secrets/NVIDIA_API_KEY`. `PUT /api/v1/speech/recognition` saves
`[speech] final_recognizer` and `[speech.nvidia] language` and `timeout_ms`:

```json
{ "final_recognizer": "nvidia", "language": "multi", "timeout_ms": 3000 }
```

It answers with the view. 422 for a time limit outside 300-15000 or any other
field: `endpoint` and `function_id` decide where the key and the audio go, so
they are edited in `sintra.toml` only. The engine reads the setting at its
next start ([speech.md](speech.md#cloud-final-transcripts)).
## MCP

`GET /api/v1/mcp` returns `promote_turns`, `search_results` and `servers`.
Each server has:

- `config`: the `[[mcp.servers]]` entry ([mcp.md](mcp.md#configuration)).
  Secrets appear only as `${NAME}` references, as written in the file.
- `status`: `name`, `transport` (`stdio` or `http`), `state` (`disabled`,
  `idle` for a deferred server not started yet, `connecting`, `connected`,
  `error`), `hidden`, `deferred`, `tools`, `last_error` and `retry_in_secs`.
- `tools`: `name` (`mcp.<server>.<tool>`), `original`, `description`,
  `enabled`, `capability` and `risk`, from the last connection.
- `secrets`: `{ "name": "DOCS_MCP_TOKEN", "source": "file" }` per reference;
  `source` is `env`, `file` or `null` when the secret is missing.

`PUT /api/v1/mcp/servers/{name}` takes one entry. `{name}` is the entry to
replace; a different `name` in the body renames it, and a new `{name}` adds
one. The configuration is validated and saved like `PUT /api/v1/config`, and
the server is reconnected within five seconds. Answers with the new `GET` body;
`422` for an invalid entry. `DELETE` answers `204`, or `404` for an unknown
name. Store secret values with `PUT /api/v1/secrets/{name}`.

`POST /api/v1/mcp/test` takes an entry, saved or not, starts it once and
answers:

```json
{ "ok": true, "elapsed_ms": 7039, "tools": [ ... ], "error": null }
```

## Skills

`GET /api/v1/skills` returns skills with `name`, `description`, `tier`
(`workspace`, `user` or `builtin`), `source` (from `skills.lock`, or `null`)
`lock` (`unlocked`, `verified` or `modified`), `enabled` and `editable`
(workspace skills only).

`GET /api/v1/skills/{name}` adds `body`, the Markdown after the frontmatter.
`POST /api/v1/skills` and `PUT /api/v1/skills/{name}` take
`{ "name", "description", "body", "enabled" }` and answer with the skill
(`201` on create). A new name in `PUT` renames the directory. `422` for an
invalid name, an empty or too long description (1024 characters) or empty
instructions; `409` when the name is taken; `403` for a builtin or installed
skill. `POST /api/v1/skills/{name}/copy` with `{ "name": "copy-name" }`, or
`{}` to keep the name and override the original, answers `201`.

`POST /api/v1/skills/install` with `{ "source": "owner/repo/path" }` downloads
and validates the skill and returns a preview without installing:

```json
{
  "preview": { "name": "pdf", "description": "...", "source": "github:owner/repo/path@main",
               "files": 4, "bytes": 18234, "sha256": "9f2c...", "replaces": false },
  "installed": false
}
```

Repeating the request with `"sha256"` from the preview installs it and
answers with `"installed": true`. `409` when the files changed since the
preview, `422` for an invalid source or `SKILL.md`, `413` when it is too
large, `502` when GitHub fails. `DELETE /api/v1/skills/{name}` answers `204`
for a workspace or installed skill, `404` for a builtin.

`GET /api/v1/skills/active` lists the conversations with skills switched on,
oldest skill first: `[{ "conversation": "discord:123", "skills": ["rude"] }]`.
`POST /api/v1/skills/active/deactivate` with `{ "conversation": "discord:123",
"name": "rude" }` switches that skill off there, or every skill there without
`name`, and answers with the same list ([skills.md](skills.md#active-skills)).

## Users

The `/users` endpoints are described in [users.md](users.md#api).

## Soundpad

`GET /api/v1/sounds` returns `{ "dir", "max_seconds", "freesound", "sounds" }`;
each sound is an entry of `soundpad.toml` ([soundpad.md](soundpad.md#folder-and-index)).
The folder is scanned again on each call, so files copied in by hand appear.

`GET /api/v1/sounds/search?q=sad%20trombone` (1-100 characters) returns
`{ "soundpad": [sounds], "internet": [candidates] }`, where a candidate is:

```json
{ "source": "myinstants", "title": "Sad Trombone",
  "audio_url": "https://www.myinstants.com/media/sounds/sadtrombone.swf.mp3",
  "page_url": "https://www.myinstants.com/en/instant/sad-trombone/",
  "licence": "unknown: uploaded by a myinstants.com user", "attribution": "myinstants.com" }
```

`POST /api/v1/sounds/fetch` takes exactly one of `candidate` (from a search),
`url` or `query`, and optionally `name`, `aliases` and `start_seconds` (for a
video clip). It answers with the stored sound. `POST /api/v1/sounds/seed`
answers `{ "added": [names], "kept": [names], "failed": [[name, reason]] }`.

`POST /api/v1/sounds/upload?name=Bruh&ext=mp3` stores the body (mp3, ogg,
oga, opus, wav, flac or m4a, at most 5 MB) once ffmpeg decodes it.
`PUT /api/v1/sounds/{id}` takes `{ "name", "aliases", "tags" }`, each
optional. `DELETE /api/v1/sounds/{id}` answers with the removed sound.

`422` for an invalid name, extension, URL or a file that is not audio,
`404` for an unknown id, `502` when a source fails or a download is refused
(a private address, too large, not audio).

## Recordings

Voice-room recordings ([recording.md](recording.md)). Every endpoint answers
`502` when `[recording] enabled` is off.

`GET /api/v1/recordings` returns `{ "dir", "max_minutes", "keep_days",
"max_total_mb", "used_bytes", "rooms", "recordings" }`. `recordings` are
manifests, newest first ([recording.md](recording.md#files)); `rooms` are the
voice rooms Sintra is in: `{ "key": "<guild>:<channel>", "guild", "channel",
"people", "recording"? }`, empty without Discord voice.

`GET /api/v1/recordings/{id}` returns one manifest; `DELETE` deletes a
finished recording (`422` while it runs) and answers with its manifest.

`GET /api/v1/recordings/{id}/audio/{layer}` serves a layer, by its id, or
`mix` as `audio/ogg; codecs=opus` with range requests (`206`), so the player
can seek; `?download=1` adds `Content-Disposition: attachment`.
`GET /api/v1/recordings/{id}/peaks/{layer}` returns the waveform: one byte
per `peak_ms` (100 ms), 0 to 255.

`POST /api/v1/recordings/rooms/{room}/start` starts recording a room, with the
spoken and posted notice ([recording.md](recording.md#consent)), and answers
`{ "id" }`. `POST /api/v1/recordings/rooms/{room}/stop` answers with the final
manifest. `POST /api/v1/recordings/{id}/play` with `{ "room", "layer"? }`
queues the mix or a layer in that room and answers `{ "id": "<title>" }`.

`404` for an unknown recording, layer or room; `422` for a recording that
runs or cannot start (already recording); `502` without Discord voice.
