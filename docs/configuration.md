# Configuration

Sintra reads one TOML file, `sintra.toml`. The path comes from `--config` or the
`SINTRA_CONFIG` environment variable. Start from
[configs/sintra.example.toml](../configs/sintra.example.toml).

Secrets never go in the file: a provider names the environment variable that
holds its key.

## Environment variables

| Variable | Default | Description |
|---|---|---|
| `SINTRA_CONFIG` | `sintra.toml` | Path to the configuration file |
| `SINTRA_GATEWAY_TOKEN` | — | Bearer token for `sintra serve`, at least 32 characters; required by that command |
| `SINTRA_LOG` | unset (errors only) | Log filter, for example `info` or `sintra_llm=debug` |
| Provider key variables | — | Named by `llm.providers[].api_key_env`, for example `NVIDIA_API_KEY` |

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
| `name` | yes | Name for logs |
| `kind` | yes | `openai-compatible` or `anthropic` |
| `base_url` | yes | API base URL |
| `model` | yes | Model id at that provider |
| `api_key_env` | no | Environment variable with the key |

## `[voice]`

| Key | Default | Description |
|---|---|---|
| `listen` | `["wake", "addressed"]` | Active listening modes: `wake`, `addressed`, `open` |
| `names` | built-in spellings | Spellings of the assistant's name |
| `volume_ceiling` | `100` | Highest volume a command can set, at most 150 |

## `[music]`

| Key | Default | Description |
|---|---|---|
| `sources` | `["radio", "soundcloud", "youtube", "local"]` | Enabled sources; add `spotify` to enable it ([music.md](music.md)) |

## `sintra serve`

| Flag | Default | Description |
|---|---|---|
| `--config`, `-c` | `sintra.toml` (`SINTRA_CONFIG`) | Configuration file |
| `--listen` | `127.0.0.1:7400` | Address and port of the HTTP server |
| `--web-dir` | unset | Directory with the built dashboard; without it only the API is served |

Generate a token with `openssl rand -hex 32`. The command refuses to start when
`SINTRA_GATEWAY_TOKEN` is unset or shorter than 32 characters.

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
