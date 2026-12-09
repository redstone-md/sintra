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
and `infrastructure/` for adapters (files, HTTP; later Discord and SQLite).

| Crate | Domain |
|---|---|
| `sintra-shared` | Shared kernel: `DomainError`, typed ids, `Locale` |
| `sintra-identity` | Principals, roles, assurance, `acl.toml` policy, `ToolGate` |
| `sintra-llm` | `Provider` port, message model, `ProviderChain` fallback, HTTP adapters (OpenAI-compatible, Anthropic), `LiveChain` |
| `sintra-agent` | Agent loop over the chain and the tool registry, in-memory chat sessions |
| `sintra-tools` | `Tool` port, risk levels, ACL-aware `ToolRegistry`, built-in tools (`time.now`) |
| `sintra-channels` | `Channel` port, capability flags, inbound and outbound events |
| `sintra-media` | `MusicQuery`, `MusicSource` port, `SourceRouter`, genre dictionary |
| `sintra-voice` | Addressing by name, fast-path grammars for music and volume |
| `sintra-config` | `sintra.toml` schema, hardware profiles, validation, `ConfigStore` and `SecretStore` |
| `sintra-catalog` | Provider presets and the models.dev model catalogue |
| `sintra-gateway` | HTTP API for the web dashboard, bearer-token auth, static files |
| `sintra-speech-protocol` | Messages between `sintra` and `sintra-speech` |
| `sintra` | Composition root and CLI |

Dependencies point inward: adapters depend on ports, ports depend on the shared
kernel, and no domain reaches into another's internals.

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

## Flow of one voice turn

1. `songbird` delivers decoded audio per speaker. The voice gateway maps each
   SSRC to a Discord user id, so the speaker is known with `Assurance::Account`.
2. The core resamples to 16 kHz and streams 20 ms frames to `sintra-speech`.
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

`HttpProvider` speaks either wire format and reads its key from `SecretStore`
on every request, so a key saved in the dashboard applies at once. Tool names
travel with `__` for `.` because both APIs allow only `[a-zA-Z0-9_-]`.
`LiveChain` rebuilds the chain when a saved configuration replaces the current
one.

## Agent loop

`Agent::run` sends the system prompt, the session history and the tools the
caller may use (`ToolRegistry::visible_specs`) to the chain. For each tool call
it checks the ACL again, validates the arguments against the tool's JSON
Schema, runs the tool and returns the output; output from untrusted sources is
wrapped in `<untrusted>` tags. Arguments that are not a JSON object are reported
back as an error. After six rounds of tool calls the next request forbids tool
calls (`tool_choice: none`) so the model must answer; calls it makes anyway are
dropped. An empty answer is stored as `(no reply)`, because providers reject
empty assistant turns in history. Calls that need a confirmation are refused for now with
`needs_confirmation`; confirmation buttons arrive with the channels (M2).

Until `acl.toml` is loaded, the agent serves only the owner: the dashboard user
(signed in with the gateway token) and `sintra chat` on the host. Chat history
lives in memory (`SessionStore`: 32 sessions, 40 messages each) until SQLite
memory lands in M1.

## Memory and privacy

- Sessions: one per peer in direct messages, one per thread or voice room in
  shared spaces.
- Storage: SQLite with FTS5; vectors (`sqlite-vec`) only when an embedder is
  configured.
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

Decisions behind this design are in [adr/](adr/).
