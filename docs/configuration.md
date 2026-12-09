# Configuration

Sintra reads one TOML file, `sintra.toml`. The path comes from `--config` or the
`SINTRA_CONFIG` environment variable. Start from
[configs/sintra.example.toml](../configs/sintra.example.toml).

Keys never go in the file: a provider names its key in `api_key_env`. Sintra
looks the name up in the process environment first, then in
`sintra.secrets.toml` next to the configuration, where the web dashboard stores
keys (mode 0600). Saving from the dashboard rewrites `sintra.toml` without its
comments. See [ADR 0007](adr/0007-dashboard-writes-config-and-keys.md).

## Environment variables

| Variable | Default | Description |
|---|---|---|
| `SINTRA_CONFIG` | `sintra.toml` | Path to the configuration file |
| `SINTRA_SECRETS` | `sintra.secrets.toml` beside the config | Secrets file for `sintra serve` |
| `SINTRA_GATEWAY_TOKEN` | — | Bearer token for `sintra serve`, at least 32 characters; required by that command |
| `SINTRA_LOG` | unset (errors only) | Log filter, for example `info` or `sintra_llm=debug` |
| Provider key variables | — | Named by `llm.providers[].api_key_env`, for example `NVIDIA_API_KEY`; win over the secrets file |

## `profile`

| Value | Hardware | Local STT streams | Piper threads |
|---|---|---|---|
| `pi4` (default) | Raspberry Pi 4, 4 GB | 2 | 2 |
| `pi5` | Raspberry Pi 5 | 4 | 3 |
| `desktop` | x86_64 or Apple Silicon | 8 | 4 |

## `[[llm.providers]]`

Tried in order; see [providers.md](providers.md).

| Key | Required | Description |
|---|---|---|
| `name` | yes | Name for logs, unique |
| `preset` | no | Catalogue preset it was created from, such as `groq`; lets the dashboard list models |
| `kind` | yes | `openai-compatible` or `anthropic` |
| `base_url` | yes | API base URL |
| `model` | yes | Model id at that provider |
| `api_key_env` | no | Name of the key; omit for keyless local servers |

## `[voice]`

| Key | Default | Description |
|---|---|---|
| `listen` | `["wake", "addressed"]` | Active listening modes: `wake`, `addressed`, `open` |
| `names` | built-in spellings | Spellings of the assistant's name; when set, they replace синтра, сентра, sintra and cintra |
| `volume_ceiling` | `100` | Highest volume a command can set, at most 150 |

## `[music]`

| Key | Default | Description |
|---|---|---|
| `sources` | `["radio", "soundcloud", "youtube", "local"]` | Enabled sources; add `spotify` to enable it ([music.md](music.md)) |

## `sintra chat`

Sends one message to the agent and prints the reply; tool steps go to stderr.
Takes `--config` and `--secrets` like `sintra serve`.

```bash
sintra chat --config sintra.toml "Который час в Токио?"
```

## `sintra serve`

| Flag | Default | Description |
|---|---|---|
| `--config`, `-c` | `sintra.toml` (`SINTRA_CONFIG`) | Configuration file |
| `--listen` | `127.0.0.1:7400` | Address and port of the HTTP server |
| `--web-dir` | unset | Directory with the built dashboard; without it only the API is served |
| `--secrets` | `sintra.secrets.toml` beside the config (`SINTRA_SECRETS`) | Where keys entered in the dashboard are stored |

Generate a token with `openssl rand -hex 32`. The command refuses to start when
`SINTRA_GATEWAY_TOKEN` is unset or shorter than 32 characters.

Unknown keys, empty provider fields and repeated provider names, listening
modes or sources are rejected.

## `acl.toml`

Ordered access rules. The first rule whose roles and capability globs match
decides; no match means deny.

```toml
[[rules]]
roles = ["owner"]
allow = ["*"]

[[rules]]
roles = ["member"]
allow = ["media.*", "timer.*"]

[[rules]]
roles = ["member"]
allow = ["mcp.*"]
min_assurance = "account"   # room | voiceprint | account
confirm = "inline"          # none | inline | owner
max_audience = 1            # deny when more people would hear the answer
```

A call from an identity weaker than `min_assurance` asks the owner to confirm in
a direct message.
