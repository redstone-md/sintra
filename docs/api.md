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
| `GET /api/v1/mcp` | MCP servers with status, tools and secret references |
| `PUT /api/v1/mcp/servers/{name}` | Add, replace or rename an MCP server |
| `DELETE /api/v1/mcp/servers/{name}` | Remove an MCP server |
| `POST /api/v1/mcp/test` | Connect to an MCP entry once and list its tools |
| `GET /api/v1/skills` | Installed and builtin skills |
| `POST /api/v1/skills/install` | Preview or install a skill from GitHub |
| `DELETE /api/v1/skills/{name}` | Remove an installed skill |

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
        "key_source": "file"
      }
    ]
  },
  "agent": {
    "max_tool_rounds": 6,
    "history_messages": 40,
    "summary_after_tokens": 6000,
    "summary_keep_messages": 10
  },
  "voice": { "listen": ["wake", "addressed"], "names": [], "volume_ceiling": 100, "restore": true, "restore_max_age_minutes": 360 },
  "music": { "sources": ["radio", "soundcloud", "youtube", "local"] },
  "channels": {
    "telegram": { "enabled": true, "token_name": "TELEGRAM_BOT_TOKEN", "token_source": "file" },
    "discord": { "enabled": false, "token_name": "DISCORD_BOT_TOKEN", "token_source": null }
  }
}
```

- `profile`: `pi4`, `pi5` or `desktop`.
- `kind`: `openai-compatible` or `anthropic`.
- `preset`: the catalogue preset the provider was created from, or `null`.
- `api_key_env`: name of the key, or `null` for keyless endpoints.
- `key_source`: `env` (process environment, wins), `file` (secrets file) or
  `null` (no key found).
- `listen`: any of `wake`, `addressed`, `open`, no repeats.
- `names`: empty means the built-in spellings (синтра, сентра, sintra, cintra, centra).
- `volume_ceiling`: 0 to 150.
- `restore_max_age_minutes`: 1 to 10080.
- `agent`: the `[agent]` section with the ranges in
  [configuration.md](configuration.md#agent); `PUT` may omit it to reset the
  defaults.
- `sources`: any of `radio`, `spotify`, `soundcloud`, `youtube`, `local`, `url`.
- `channels`: which chat platforms to connect. Tokens are secrets and are not
  part of the configuration: `token_name` is the fixed name to store the token
  under, `token_source` is `env`, `file` or `null` like `key_source`.

`PUT /api/v1/config` takes the same object without `path`, `key_source`,
`token_name` and `token_source`, and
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
and `lock` (`unlocked`, `verified` or `modified`).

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
large, `502` when GitHub fails. `DELETE /api/v1/skills/{name}` answers `204`,
or `404` unless it is a skill in the user directory.
