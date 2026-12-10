# Parity matrix

[Overview](README.md) · [Matrix](matrix.md) · [Roadmap P1–P4](roadmap.md) · [Roadmap P5–P9](roadmap-later.md)

## 1 Runtime, distribution, install

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Single binary, small RSS | Go, 10–20 MB RSS claimed | partial: Rust single binary, no RSS budget measured (Pi benchmarks are the M0 spike) | adopt: set a budget (core without speech < 60 MB RSS) and measure it in CI on aarch64 | P2 |
| Multi-arch builds | amd64, armv6/7, arm64, riscv64, mipsle, loong64 | partial: x86_64 and arm64 glibc archives | adopt armv7 and a static aarch64 musl build. Skip MIPS, LoongArch and RISC-V: they are not voice targets | P2 |
| Install methods | auto-detect download, releases, make, Docker, APK/Termux, macOS app | partial: release archives only | adopt: Docker image, systemd unit, install script. Skip APK, Termux and the macOS app bundle: outside the Pi focus | P2 |
| Docker compose profiles | agent, gateway, launcher; slim, full and heavy images | missing | adopt one multi-arch image (dashboard included) plus an optional `-full` image with Node/Python for MCP servers | P2 |
| Self-update | `picoclaw update` with SHA256 check and in-place replace | missing | adopt-later: `sintra update` with checksum verification. With Docker or apt it is not needed | P2 |
| Onboarding | `onboard` writes config, workspace templates and optional encryption | missing | adopt: `sintra init` writes sintra.toml, acl.toml, secrets and the workspace. An interactive wizard (picoclaw only has it on the roadmap) is worth doing for RU/EN users | P2 |
| Migrate from OpenClaw | `migrate` for config and workspace | missing | adopt-later, limited to importing workspace files (SOUL/USER/MEMORY/skills). Skip config conversion: no user base on OpenClaw | P9 |
| PID singleton | PID file with token and stale detection | missing | adopt: lock file (flock) next to the DB | P2 |

## 2 Config and secrets

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Config file with strict schema | JSON, unknown fields reported | done: TOML, unknown keys rejected | — | — |
| Schema version + auto-migration | v0→v3 with backup | missing | adopt: a `version` key and a migration chain in `sintra-config`; back up before rewriting | P2 |
| Secrets split from config | `.security.yml` | done: `sintra.secrets.toml`, mode 0600, env wins (ADR 0007) | — | — |
| `file://` / `enc://` secret refs | AES-GCM, key derived from SSH key + passphrase | missing | adopt `file://` (cheap, works with Docker secrets). adopt-later encryption with the `age` crate (passphrase), not a home-made KDF | P6 |
| Env overrides | ~190 `PICOCLAW_*` fields | partial: paths and keys only | adopt-later for the fields people set in Docker (listen, log level, model) | P2 |
| Hot reload | polling, recreate agent | done: supervisor every 5 s, LiveChain | — | — |
| Config reset | `config reset` keeps keys, makes a backup | missing | adopt (cheap) | P2 |
| Parse diagnostics with line/column | yes | partial: TOML errors carry spans | make sure the CLI and dashboard show them | P2 |

## 3 LLM providers

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| OpenAI-compatible + Anthropic wire formats | yes | done | — | — |
| Provider catalog/presets | ~45 | done: 24 presets plus models.dev | extend presets as needed (Mistral, Cerebras, Ollama, LM Studio, vLLM). Check RU providers: YandexGPT has an OpenAI-compatible endpoint; GigaChat needs its own adapter | P3 |
| Gemini native API | yes | missing (reachable through Gemini's OpenAI-compatible endpoint) | adopt-later, only if thinking or grounding features are needed | P9 |
| Azure, Bedrock | build-tag gated | missing | Azure: adopt-later through the OpenAI-compatible path. Bedrock: skip, the AWS SDK adds a lot to the binary | P9 / skip |
| Fallback chain | candidates with abort/retry classes | done: ProviderChain with error classes | — | — |
| Cooldown with exponential backoff | 1m→5m→25m→1h; billing 5h→24h | done: `Cooldowns` keyed by provider+model, rate limit and outage 1m→5m→25m→1h, misconfigured 5m→25m→1h→5h, billing 5h→24h; skipped unless all cool | per-key cooldowns arrive with multiple keys | P1 |
| Multiple API keys per model | expanded into virtual fallbacks | missing | adopt | P3 |
| RPM token bucket per model | yes | missing (rates are per principal only) | adopt: the `governor` crate or reuse the existing token bucket | P3 |
| Round-robin over the same model alias | yes | missing | adopt-later | P9 |
| Token streaming (SSE) | yes, idle timeout | done: `Provider::stream` for both wire formats, 90 s idle timeout, non-streaming fallback when refused; the chain falls back only before the first delta | channels and the web chat consume it later in P1 | P1 |
| Thinking level / reasoning content | per model | missing | adopt: a `reasoning` field per provider; never forward reasoning to voice | P3 |
| Prompt caching | Anthropic `cache_control`, OpenAI `prompt_cache_key` | done: `cache_control` on the first system block; `prompt_cache_key` to api.openai.com only | — | P1 |
| Vision / image model + fallbacks | yes | missing | adopt | P6 |
| Light/heavy model routing | rule classifier | missing | adopt. Sintra already has a voice fast path that needs no LLM, so routing is the next tier: cheap model for simple turns | P7 |
| OAuth subscription logins (ChatGPT/Codex, Claude setup-token, Antigravity) | yes | missing | skip: these use consumer subscriptions outside the API terms, the endpoints are unofficial, and they break often | skip |
| CLI subprocess providers (claude-cli, codex-cli), Copilot SDK | yes | missing | skip: needs Node CLIs on the Pi, and they run with permission bypass flags | skip |
| Add model from a `/models` endpoint | `model add` | partial: dashboard model picker | adopt a CLI equivalent | P2 |
| Tool schema simplification for weak providers | `tool_schema_transform` | missing | adopt-later (useful for small local models) | P9 |
| Native web-search passthrough | OpenAI/Azure only | missing | adopt-later | P9 |
| Auth-error hints (invalid/missing/expired key) | yes | partial: localized "model unavailable" reply | adopt: specific hints in the dashboard and owner DM | P3 |

## 4 Agent loop

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Iterative tool loop | max 20 iterations, configurable | done: `agent.max_tool_rounds` (default 6, 1–30), then `tool_choice: none` | — | P1 |
| Argument validation against JSON Schema | yes | done | — | — |
| Transient LLM retry with backoff | yes | done: two jittered retries (`backon`) on an outage before moving on | — | P1 |
| Emergency compaction on context overflow | yes | done: drops the older half of the history and retries once | — | P1 |
| `/stop` cancels a turn | yes | done: a `CancellationToken` per conversation, `Agent::run_until_cancelled`; waiting messages are dropped | — | P1 |
| Steering (new message injected mid-turn) | queue of 10, one-at-a-time or all | missing | adopt for text. Voice barge-in is the same idea and is built in P4 | P7 |
| Parallel turns across sessions | worker pool | done: lanes, 4 global | — | — |
| Parallel tool calls in one round | yes | missing | adopt for Read-risk tools only | P3 |
| Split replies on `<\|[SPLIT]\|>` marker | yes | missing | adopt-later (cheap) | P9 |
| Turn profiles (strip history/prompt/tools) | yes | missing | skip: the ACL already narrows tools per role | skip |
| Hooks: observer, interceptor, approval, external process | yes | missing | adopt-later: approval is already covered by ACL confirmation. Add observer/interceptor hooks as a trait plus JSON-RPC stdio processes | P7 |
| Runtime event bus with filtering | yes | missing | adopt a light version: a `tokio::broadcast` of typed events, logged through `tracing`; feeds the dashboard live view | P2 |
| Self-evolution (learn skills from turns) | observe/draft/apply | missing | adopt-later, draft mode only and the owner approves; only after skills exist | P9 |

## 5 Context, memory, sessions

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Persistent session history | append-only JSONL | done: SQLite WAL, 40 messages, 500 conversations | — | — |
| Session scoping (chat/sender/topic, dm_scope presets) | yes | partial: per conversation; forum topics separate | adopt-later: per-sender scope inside groups | P5 |
| Cross-channel identity links | `identity_links` | done: ACL `Directory` | — | — |
| Persona files (SOUL.md, USER.md, AGENT.md frontmatter) | yes, reloaded on mtime change | partial: fixed short prompt | adopt: workspace `SOUL.md` plus per-person profile from acl.toml people; reload on mtime | P5 |
| Long-term memory (MEMORY.md + daily notes) | file-based, maintained through generic file tools | planned: FTS5 + vectors | adopt, as SQLite tables with dedicated `memory.save/search/forget` tools scoped per person. No free-form file writes | P5 |
| Summarization at a threshold | 20 messages or 75 % of the window | done: background summary after a turn past `agent.soft_compact_percent` of a budget sized from the model's window on models.dev, a synchronous one past the whole budget, one system note stored with the session | — | P1 |
| Hierarchical compaction + recall tools (`short_grep`/`short_expand`) | seahorse, SQLite FTS5 | planned (FTS5) | adopt: same idea in the existing `sintra.db` | P5 |
| Vector memory | none | planned (`sqlite-vec`, optional) | adopt-later; an advantage over picoclaw | P5 |
| Token estimator + `/context` | yes | partial: heuristic `estimate_messages` and `/context`; no usage view in the dashboard | adopt: show usage in the dashboard | P1 |
| Layered prompt builder with cache-stable prefix | yes | partial: fixed system prompt first (cached), summary note after it | adopt: layers with persona files | P1 |

## 6 Sub-agents and multi-agent

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| `spawn` (async) / `spawn_status` / `subagent` (sync) | depth 3, 5 concurrent, token budget | missing | adopt: background jobs report back to the origin chat; owner role only by default | P7 |
| `delegate` to another configured agent | yes | missing | adopt-later | P7 |
| Agent list + dispatch rules (channel/chat/sender…) | yes | missing | adopt-later. ACL roles already cover most "different behaviour per person"; add agents only for different personas or models | P7 |
| Peer-agent discovery in the prompt | yes | missing | comes with the two rows above | P7 |
| `/subagents` tree | yes | missing | adopt with spawn | P7 |

## 7 Chat commands

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Command framework (handled without LLM, unknown commands pass through) | yes | done: `CommandService` in `sintra-host`, shared by Telegram, Discord and the dashboard; Slack joins with its adapter | — | P1 |
| /start /help /clear /stop /context /reload | yes | done: all but `/reload`, plus `/status` | `/reload` is not needed because the supervisor reloads automatically | P1 |
| /btw (side question, not saved) | yes | done | — | P1 |
| /switch model, /show, /list, /check | yes | done: `/model [name]` shows the providers or puts one first per conversation, behind the `command.model` capability | — | P1 |
| /use <skill> | yes | done: `/use <skill> [request]` in every chat and the command menus | — | P3 |
| Native command menus | Telegram BotCommand | done: Telegram `setMyCommands` (default, `en`, `ru`), Discord global application commands with deferred replies | — | P1 |

## 8 Tools

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Tool result model (for LLM / for user / silent / error, media refs) | yes | partial: `tainted` flag, `<untrusted>` wrapping, truncation | adopt `for_user`, `silent` and media refs | P1 |
| Per-tool enable flags + per-agent allowlist | yes | done and stronger: ACL capability globs × role × assurance × audience | — | — |
| Sensitive-data filtering of tool output | `[FILTERED]` | missing | adopt: an Aho-Corasick filter built from SecretStore values | P1 |
| `web_search` (Brave, Tavily, SearXNG, DDG, …; auto fallback) | yes | done: `web.search` ([tools.md](../tools.md)) | adopt: SearXNG, Brave, Tavily, plus DuckDuckGo HTML with no key; key rotation | P1 |
| `web_fetch` with SSRF guard and size cap | yes | done: `web.fetch` | adopt: check the resolved IP, pin the connection, size cap, readable-text extraction | P1 |
| `message` tool (proactive send, media) | yes | partial: `message.send` text to here, a DM, the voice room, Telegram or Discord; other people and chats need `message.others`; no media | media with vision | P1 |
| Reminders / timers / cron tool | yes | done: `timer.*`, `alarm.*`, `reminder.*`, `schedule.task`, plus a timer fast path without the LLM in RU and EN | — | P1 |
| `reaction` tool | yes | missing | adopt-later | P9 |
| fs tools (read/write/edit/append/list) | workspace sandbox | missing | adopt, owner only, confined to the workspace with `cap-std` | P6 |
| `exec` with background sessions and PTY | regex deny list, allow_remote | missing | adopt, owner only with Account assurance plus confirmation; real sandbox (see Security) rather than regex | P6 |
| `send_file`, `load_image` | yes | missing | adopt with vision | P6 |
| `send_tts` | yes | missing | adopt with cloud/local TTS | P4 |
| Hidden tools + BM25/regex tool search | yes | done: hidden and deferred MCP servers, `tools.search` over in-memory SQLite FTS5 (BM25), promotion for `mcp.promote_turns` turns | — | P3 |
| I2C / SPI / serial | Linux only | missing | adopt-later behind a cargo feature `hardware` (the Pi has the buses); or ship as an MCP server | P9 |
| USB hotplug notifications | udevadm | missing | skip for now: niche, and libudev complicates cross-compiling | skip |

## 9 Scheduling

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Persistent scheduler (at, every, cron expression) | jobs.json; ignores the `tz` field | done: `sintra-scheduler`, jobs in `sintra.db`, IANA zone per job or person, catch-up with a grace period | — | P1 |
| Job modes: agent turn / direct message / shell command | yes | partial: agent turn and message | shell jobs come after exec in P6 | P6 |
| `cron` CLI | list/add/remove/enable/disable | missing | adopt | P2 |
| Heartbeat (periodic HEARTBEAT.md turn) | default every 30 min | missing | adopt-later, off by default (one LLM call per tick) | P7 |

## 10 Skills

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| SKILL.md format, 3-tier lookup (workspace > global > builtin), catalog in prompt | yes | done: `sintra-skills`, YAML or JSON frontmatter, `skills.read` | — | P3 |
| Install from GitHub / ClawHub, search with cache | yes, malware flag from ClawHub | partial: GitHub (owner/repo/path, tree and blob URLs), owner only, preview and confirmation, `skills.lock` with SHA-256; no ClawHub or search | adopt ClawHub and search | P3 |
| `find_skills` / `install_skill` agent tools | yes | missing | adopt; install needs confirmation | P3 |
| Builtin skills (weather, summarize, skill-creator, github, tmux, agent-browser, hardware) | yes | partial: skill-creator; weather is a built-in tool (`weather.now`, `weather.forecast`) | Skip agent-browser (Chromium on a Pi) and Sipeed hardware | P3 |
| Skills CLI and dashboard page | yes | done: `sintra skills list|install|remove`, Skills page | add `search` with ClawHub | P3 |

## 11 MCP

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| MCP client (stdio, SSE, streamable HTTP), reconnect | yes | done: `sintra-mcp` over `rmcp`, stdio and streamable HTTP (no legacy SSE), backoff reconnect, `mcp.<server>.<tool>` with ACL capability and risk | — | P3 |
| Deferred servers + tool discovery | yes | done | — | P3 |
| `mcp` CLI (add/list/show/test/remove) and dashboard page | yes | done | — | P3 |
| Sintra as an MCP server | not present | missing | exceed (adopt-later): expose music, voice and `say` controls to other agents and Home Assistant | P9 |

## 12 Security

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Sender allowlist (`allow_from`) | per channel, empty = open | done and stronger: ACL, default deny, assurance levels | — | — |
| Group trigger (mention / prefix) | yes | done: `GroupAddressing` (mention, reply, voice name) | — | — |
| Remote exec lockout | `allow_remote` | covered by ACL policy (capability × assurance) | — | — |
| Workspace sandbox for file tools | Go `os.Root` | n/a until P6 | adopt with `cap-std` | P6 |
| Child-process isolation | bwrap on Linux | missing | adopt: bwrap when installed, otherwise Landlock (kernel ≥ 5.13; Pi OS kernels have it) plus rlimits; apply to exec, MCP stdio servers and hooks | P6 |
| Exec deny regexes | ~45 patterns | missing | adopt only as defence in depth; the sandbox and confirmations are the real control | P6 |
| SSRF guard | yes | done: `web.fetch` address guard | adopt with `web_fetch` | P1 |
| Dashboard auth | password, bcrypt, cookie, login rate limit, CIDR allowlist | partial: bearer token ≥ 32 chars, constant-time compare | adopt-later: password login with argon2 and a rate limit; CIDR allowlist | P2 |
| Masking secrets in logs | Telegram token in 3rd-party logs | unknown | adopt: a `tracing` layer that redacts SecretStore values | P2 |

## 13 Channels

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Telegram text | yes | done | — | — |
| Telegram media in (photos, voice, albums), media out, quoted reply | yes | missing | adopt: voice notes → ASR in P4, images in P6, quoted reply in P1 | P1 / P4 / P6 |
| Discord text | yes | done | — | — |
| Discord voice (listen + speak) | cloud ASR/TTS, 1.5 s silence VAD | done: songbird per-speaker receive, `/join` and owner follow, fast path, voice agent turns, spoken replies, barge-in; a live DAVE test is open | adopt and exceed (section 3) | P4 |
| Slack (Socket Mode) | yes | planned (M2) | adopt | P3 |
| Slack / Teams incoming webhooks (output only) | yes | missing | adopt-later (cheap; useful for cron output) | P8 |
| Matrix (E2EE) | yes | missing | adopt-later, feature-gated (heavy dependency) | P8 |
| WhatsApp | bridge or native whatsmeow | missing | adopt-later through an external bridge; no mature Rust client | P8 |
| VK | text only; voice declared but not working | missing | adopt-later: relevant for RU users; can be better than picoclaw (voice messages through ASR) | P8 |
| IRC | yes | missing | adopt-later (small) | P9 |
| MQTT request/response | yes | missing | adopt: Home Assistant/ESPHome synergy with M5 | P8 |
| Delta Chat / email | Delta Chat RPC | missing | adopt-later: Delta Chat through the `deltachat-rpc-server` subprocess | P9 |
| Native WebSocket protocol (Pico) for web chat and clients | yes | missing (axum `ws` feature enabled, no route) | adopt: `/api/v1/ws` for dashboard streaming and later for satellites/apps | P1 |
| Pico client (chain instances) | yes | missing | skip: no use case | skip |
| Feishu, DingTalk, WeCom, Weixin, QQ, OneBot | yes | missing | skip: China-only platforms | skip |
| LINE | yes | missing | skip: low demand in the RU/EN target | skip |
| MaixCam | yes | missing | skip: Sipeed hardware-specific | skip |
| Multi-instance channels (two bots of one type) | yes | unknown (ChannelKind enum) | adopt-later: named channel entries | P8 |
| Hot reload of a single channel | config hash diff | done: supervisor uses config + token hashes | — | — |

## 14 Channel UX

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Typing indicator | many channels | partial: Telegram | adopt for Discord | P1 |
| "Thinking…" placeholder then edit | yes | missing (`Caps.edit` exists) | adopt | P1 |
| Streaming edits (throttled) | Telegram drafts, WS | missing | adopt: Telegram edit/draft, Discord edit, WS | P1 |
| Tool-progress message | animated, edited in place | partial: dashboard shows tool steps | adopt for chats | P1 |
| Long-message splitting | per-platform limits, code-fence aware | done: `split.rs` | check fence-awareness | P1 |
| Outbound queue with rate limit and retry | per channel | unknown/missing | adopt | P1 |
| Quoted-reply context | Telegram, Discord, Feishu | missing | adopt | P1 |
| Acknowledgement reaction | Slack, Feishu, OneBot | missing | adopt-later | P9 |
| Reasoning to a separate channel | yes | missing | skip: low value | skip |
| Confirmation buttons | none (picoclaw uses `confirm=true` parameters) | planned (M2) | adopt; this is where Sintra exceeds picoclaw | P1 |

## 15 Voice and audio

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Cloud ASR (Whisper-compatible, ElevenLabs, audio LLMs) | yes | missing (listed in docs only) | adopt: Groq/OpenAI Whisper-compatible endpoints first | P4 |
| Cloud TTS (OpenAI-compatible `/audio/speech`) | yes | missing | adopt | P4 |
| Local VAD/STT/KWS/TTS | none | planned (M4: sherpa-onnx, Piper) | adopt; Sintra's main differentiator | P4 |
| Voice-message transcription in chat channels | yes | missing | adopt | P4 |
| Per-channel voice capability detection | yes | partial: `Caps` flags voice_in/voice_out/per_speaker_audio | finish wiring | P4 |
| Sentence splitter for streamed TTS | yes | done: clause by clause, played in order | adopt | P4 |
| Wake names / addressing, number words, fast-path grammar | none | done, wired into Discord voice through `VoiceRouter` | — | P4 |

## 16 Gateway, ops, CLI

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Daemon mode | `gateway` | done: `serve` | — | — |
| Health endpoints | /health, /ready, /reload | partial: /healthz | add /readyz with named checks | P2 |
| Logging to file | gateway.log, no rotation | unknown | adopt rotation with `tracing-appender` | P2 |
| Panic log | yes | missing | adopt-later: panic hook into the log | P2 |
| `status`, `version` | yes | missing (`check-config` exists) | adopt | P2 |
| `agent` REPL | readline | partial: `chat` one-shot | adopt a REPL with `rustyline` | P2 |
| `channels`, `skills`, `mcp`, `cron`, `model` subcommands | yes | partial: `skills`, `mcp` | adopt alongside each feature | P2 / P3 |
| systemd unit / autostart | XDG autostart only, no systemd | missing | adopt a systemd unit with `sd-notify` watchdog | P2 |
| CI on push/PR | n/a | release workflow only, by the owner's decision | skip: checks run locally and on `v*` tags to save CI minutes | skip |

## 17 Web dashboard

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| Chat with streaming, reasoning toggle, attachments, session history | yes | partial: chat with tool steps; no streaming or history browser | adopt streaming (P1) and the session browser (P5) | P1 / P5 |
| Models page (status probe, fallback editor, test) | yes | done (preset/model picker, test) | add a fallback-order editor | P3 |
| Channels config | 16 forms, QR logins | partial: Telegram, Discord | grows with the channels | P3 / P8 |
| Tools page | yes | missing | adopt: shows the ACL capability each tool needs | P3 |
| Skills page + hub | yes | partial: Skills page with GitHub install; no hub | adopt the hub with ClawHub | P3 |
| MCP servers editor | yes | done: MCP page with status, form, test and per-tool switches | — | P3 |
| Raw config editor | yes | partial: `GET/PUT /config` | adopt-later UI | P2 |
| Logs page with level switch | yes | missing | adopt: SSE/WS tail of a ring buffer | P2 |
| Gateway start/stop process manager | yes | n/a (single process with supervisor) | skip: not needed | skip |
| OAuth credentials page | yes | missing | skip (see Providers) | skip |
| ACL / people editor | not present | missing | Sintra-specific: adopt | P2 |
| Memory browser | not present | missing | Sintra-specific: adopt (view and delete per person) | P5 |
| Voice/music controls | not present | missing | Sintra-specific: adopt | P4 |
| PWA manifest, theme, i18n | en/zh/…, PWA | done: RU/EN, light/dark | PWA: adopt-later | P9 |
| System tray, Android APK | yes | missing | skip: headless Pi | skip |

## 18 Dev and roadmap items

| Feature | picoclaw | Sintra today | Decision | Milestone |
|---|---|---|---|---|
| membench (memory recall eval on LoCoMo) | yes | missing | adopt-later as a dev tool, once P5 memory lands | P9 |
| Echo server example | yes | missing | skip | skip |
| ClawdChat social network | documentation only | n/a | skip | skip |
| picoclaw roadmap items (swarm, AIEOS, Android control) | not implemented | n/a | skip | skip |
