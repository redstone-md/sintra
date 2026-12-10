# MCP servers

Sintra is a [Model Context Protocol](https://modelcontextprotocol.io) client.
Tools of the servers in `[[mcp.servers]]` reach the agent as
`mcp.<server>.<tool>`, next to the built-in tools, under the same `acl.toml`
checks. The client is `sintra-mcp`, built on the official Rust SDK `rmcp` with
rustls.

## Transports

| Transport | Keys | Notes |
|---|---|---|
| stdio | `command`, `args`, `env`, `env_file` | A child process started by `sintra serve`, in the directory of `sintra.toml` |
| Streamable HTTP | `url`, `headers` | `http` or `https`; SSE-only servers of the 2024 spec are not supported |

A child gets a clean environment: `PATH`, `HOME`, `USER`, `LOGNAME`, `LANG`,
`LC_*`, `TZ`, `TMPDIR`, `XDG_*`, certificate and proxy variables, then
`env_file`, then `env`. Provider keys, bot tokens and `SINTRA_*` variables are
never passed on. Its stderr goes to the log at `debug`
(`SINTRA_LOG=sintra_mcp=debug`).

## Configuration

```toml
[mcp]
promote_turns = 3
search_results = 5

[[mcp.servers]]
name = "files"
command = "npx"
args = ["-y", "@modelcontextprotocol/server-filesystem", "/srv/share"]
deferred = true
timeout_secs = 60

[mcp.servers.tools.write_file]
enabled = false

[[mcp.servers]]
name = "docs"
url = "https://mcp.example.com/mcp"
headers = { Authorization = "Bearer ${DOCS_MCP_TOKEN}" }
hidden = true
```

`[mcp]`:

| Key | Default | Description |
|---|---|---|
| `promote_turns` | `3` | Turns a tool found by `tools.search` stays offered after the current one, 1 to 50 |
| `search_results` | `5` | Most tools one `tools.search` returns, 1 to 20 |

`[[mcp.servers]]`:

| Key | Default | Description |
|---|---|---|
| `name` | — | Lowercase letters, digits and single hyphens, at most 32 characters, unique |
| `enabled` | `true` | `false` keeps the entry and starts nothing |
| `command`, `args` | — | Program and arguments of a stdio server; relative paths are beside the config |
| `env` | `{}` | Variables for the child; values may contain `${SECRET}` |
| `env_file` | unset | File of `NAME=value` lines for the child, relative to the config |
| `url` | — | Streamable HTTP endpoint; exactly one of `command` and `url` |
| `headers` | `{}` | HTTP headers; values may contain `${SECRET}` |
| `hidden` | `false` | Tools stay out of the model's tool list until `tools.search` finds them |
| `deferred` | `false` | Connect on the first `tools.search` that needs the server, not at start; implies `hidden` |
| `timeout_secs` | `30` | Connecting and each call, 1 to 600 |
| `max_output_chars` | `6000` | Longer results are cut with `[output truncated: X of Y characters shown]`, 500 to 7500 |
| `capability` | `mcp.<name>` | `acl.toml` capability of the server's tools |
| `risk` | `act` | `read`, `act`, `sensitive` or `exfil` |
| `tools.<tool>` | — | Per tool: `enabled`, `capability`, `risk` |

`${NAME}` is looked up like a provider key: the environment first, then
`sintra.secrets.toml`. Bot tokens and `SINTRA_*` names cannot be referenced.
The dashboard and `GET /api/v1/mcp` show only the `${NAME}` form and whether
each secret is set. A missing secret puts the server in `error` with a message
that names the secret.

## Tools and access

- Names: `mcp.<server>.<tool>`. A tool name with other characters than
  letters, digits, `_` and `-`, or one too long for the 64-character limit of
  LLM APIs, gets a short hash suffix; the original name is used for the call.
- Every MCP result is tainted (third-party text, see
  [architecture.md](architecture.md#identity-and-access)).
- Default risk is `act`: a guest rule must allow `mcp.<server>` or the tool's
  own capability before anyone but the owner can use it. Rules in `acl.toml`
  match the capability, for example `allow = ["mcp.files"]` or `allow =
  ["mcp.*"]`; also allow `tools.search` where hidden servers should be
  searchable.
- A server error result (`isError`) reaches the model as text starting with
  `error:`; a timeout or a lost connection is reported as an unavailable tool.

## Discovery

Hidden and deferred servers keep large tool sets out of every prompt. When at
least one is enabled, the model gets `tools.search` (risk `read`). It ranks the
hidden tools the asker may use with SQLite FTS5 BM25 over names and
descriptions, connects deferred servers it needs, and returns the matches. The
matches are offered in the current turn and the next `promote_turns` turns of
the same conversation.

## Connections

`sintra serve` connects enabled, non-deferred servers at start and checks them
every 5 seconds. A failed or closed connection is retried with exponential
backoff from 2 seconds to 5 minutes with jitter; `GET /api/v1/status` shows
`retry_in_secs`. The tool list is read when a connection opens;
`tools/list_changed` notifications are ignored until the next reconnect.
Servers added or changed in the dashboard are applied within 5 seconds; edits
by `sintra mcp` reach a running `sintra serve` after a restart.

## CLI

```bash
sintra mcp add files --deferred --timeout 60 -- npx -y @modelcontextprotocol/server-filesystem /srv/share
sintra mcp add docs --url https://mcp.example.com/mcp --header 'Authorization=Bearer ${DOCS_MCP_TOKEN}' --hidden
sintra mcp list
sintra mcp show docs     # entry, secrets set or missing, tools
sintra mcp test files    # connect once and list the tools
sintra mcp remove docs
```

`add` also takes `--env NAME=VALUE`, `--env-file`, `--capability`, `--risk`
and `--disabled`. It rewrites `sintra.toml` without its comments.

## Dashboard

The MCP page lists servers with their state, transport, tool count and last
error. "Add server" and "Edit" open a form for every key above; secret
references get a field to store the value in the secrets file. "Test" connects
once with the unsaved form. Each server card lists its tools with a switch that
writes `tools.<tool>.enabled`.

## Raspberry Pi

Every stdio server is a separate process. On x86-64,
`npx -y @modelcontextprotocol/server-everything` used about 165 MB: 100 MB for
the npm wrapper and 66 MB for the Node.js server. `uvx` servers cost a Python
interpreter each. On a Pi 4 with 4 GB:

- prefer HTTP servers or native binaries;
- install Node.js servers once with `npm i -g <package>` and set `command` to
  the installed binary, which drops the npm wrapper and the download at start;
- mark servers used now and then `deferred`, so they start only when needed.
