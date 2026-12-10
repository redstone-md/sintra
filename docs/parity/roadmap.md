# Parity roadmap: P1–P4

[Overview](README.md) · [Matrix](matrix.md) · [Roadmap P1–P4](roadmap.md) · [Roadmap P5–P9](roadmap-later.md)

General rules for every phase:
- **TLS:** use rustls only. Build `reqwest` with `default-features = false` and the `rustls-tls` feature, and pick the rustls feature of every SDK. Add a `cargo-deny` ban on `openssl-sys`.
- **Build size:** keep the 300-line file limit. Feature-gate every heavy dependency.
- **Measurement:** measure RSS and binary size on the Pi 4 in each phase.

## P1: Text agent essentials

**Why first:** this is what users notice in daily use and what voice needs later (streaming, timers, commands).

**Deliverables**
- **Streaming**
  - Add `Provider::stream` (SSE) for OpenAI-compatible and Anthropic, with an idle timeout.
  - `Agent::run` emits events (text delta, tool start/end, usage).
- **Provider chain**
  - Prompt caching: Anthropic `cache_control` on the stable system block.
  - A cooldown map with backoff in `ProviderChain`.
  - Transient retry.
  - The tool-round limit becomes configurable.
- **Context**
  - Heuristic token estimator.
  - Rolling summary when history passes a threshold.
  - Emergency trim on context-overflow errors.
  - `/context`.
- **Command registry** in `sintra-host`: `/help /clear /stop /context /btw /model /status`.
  - Telegram `setMyCommands`.
  - Discord application commands.
  - `/stop` uses a `CancellationToken` per lane.
- **Tools in `sintra-tools/src/builtin/`**
  - Done: `web.search` (SearXNG, Brave, Tavily, DuckDuckGo HTML) with key rotation ([tools.md](../tools.md)).
  - Done: `web.fetch` with an SSRF guard (resolve, reject private/loopback/link-local, pin the IP, byte cap) and readable-text extraction.
  - `message.send`, ACL-checked per target conversation. **Done** (`message.others` for other people and chats).
  - `reminder.*` / `schedule.*`. **Done**, with `timer.*` and `alarm.*` ([scheduler.md](../scheduler.md)).
- **Scheduler crate** (**done**, [scheduler.md](../scheduler.md))
  - New crate `sintra-scheduler`, storing jobs in SQLite in `sintra.db`.
  - Supports one-shot, interval and cron jobs, with IANA time zones per job or per person locale.
  - Two job modes: deliver a message, or run an agent turn as the job owner's principal.
- **Confirmations**
  - Telegram inline keyboard and Discord buttons for `needs_confirmation`.
  - Pending confirmations stored with a TTL.
  - Closes the M2 item.
- **Secret filter**: an Aho-Corasick filter over tool output, built from SecretStore values.
- **Channel UX**
  - Placeholder then edit.
  - Throttled streaming edits.
  - Tool-progress line.
  - Quoted-reply context.
  - Outbound queue with per-platform rate limits and retry.
  - Discord typing.
- **WebSocket**: `/api/v1/ws` in `sintra-gateway` (axum `ws`, already enabled) carrying the same event stream; the dashboard chat switches to it.

**Crates to change**
- `sintra-llm`, `sintra-agent`, `sintra-tools`, `sintra-host`, `sintra-channels`, `sintra-gateway`, `web/src/features/chat`.
- New: `sintra-scheduler`.

**Libraries**
- SSE: `reqwest` (`stream` feature) + `eventsource-stream`.
- Scheduling: `croner` or `cron` for expressions, `chrono-tz`.
- Filtering and SSRF: `aho-corasick`, `ipnet`.
- HTML extraction: `scraper` + `htmd` or `html2text` (or `dom_smoothie` for readability).
- Cancellation: `tokio-util` (`CancellationToken`).
- Rate limits: `governor`.
- Telegram HTML: `pulldown-cmark`.

**Pi 4 risks**
- Negligible RAM.
- The HTML parser adds about 1–2 MB to the binary.
- Throttle Telegram edits (≥ 1 s) to avoid 429s.

## P2: Ops baseline and CLI parity

**Deliverables**
- **Packaging and service**
  - Multi-arch Docker image (amd64, arm64, armv7) built from the zigbuild artifacts with the dashboard; `debian:stable-slim` or distroless `cc` base; `docker-compose.yml`.
  - systemd unit with `Type=notify`, a watchdog and hardening (`ProtectSystem=strict`, `NoNewPrivileges`).
  - Install script.
- **Build and CI**
  - armv7 target.
  - Optional static aarch64 musl build.
    - An RSS/size report job.
- **CLI**
  - `sintra init` (interactive RU/EN wizard: provider preset, key, Telegram/Discord token, owner account, writes all files).
  - `sintra status`, `sintra version` (git hash, build time).
  - REPL mode for `chat`.
  - `sintra config reset`.
  - `sintra model add`.
  - `sintra cron …`.
  - `sintra update` (optional; checksum-verified GitHub release).
- **Config and runtime**
  - Config `version` key plus a migration chain with backup.
  - Env overrides for listen, log level and model.
  - flock singleton.
  - `/readyz`.
- **Logging**
  - Rotating file logs.
  - A redaction layer.
  - Panic hook.
  - A ring buffer for the logs page.
- **Event bus**: a typed `tokio::broadcast` channel feeding logs and the dashboard live status.
- **Dashboard**
  - Logs page.
  - ACL/people editor (reads and writes `acl.toml` atomically, validated).
  - Optional password login (argon2) with a login rate limit.

**Crates to change**
- `crates/sintra/src/cli/`, `sintra-config`, `sintra-gateway`, `web/src/features/{logs,people}`.
- New: `deploy/` (Dockerfile, compose, systemd).
- `.github/workflows/`.

**Libraries**
- CLI and service: `clap` (likely already used), `rustyline`, `dialoguer` or `inquire` (wizard), `sd-notify`.
- Files and logs: `fs4` or `fd-lock`, `tracing-appender`.
- Update and auth: `self_update` (rustls feature) or plain `reqwest` + `sha2` + `flate2`/`tar`; `argon2`.

**Pi 4 risks**
- armv7 with zigbuild: bundled SQLite builds fine. Check that every C dependency compiles with `zig cc` for `armv7-unknown-linux-gnueabihf`.
- musl static: musl's allocator is slow, so use `mimalloc` or keep glibc.
- SD-card wear from logs: rotate and cap total size.

## P3: Extensibility (= M2): MCP, skills, Slack, provider extras

**Deliverables**
- **New crate `sintra-mcp`** (done; see [mcp.md](../mcp.md))
  - `rmcp` client for child-process and streamable-HTTP servers.
  - Config section `[[mcp.servers]]` (command/args/env/env_file or url/headers, `deferred`).
  - Reconnect on dropped sessions.
  - Tools registered as `mcp.<server>.<tool>`, each mapped to an ACL capability and a Risk (default Act + tainted).
  - Large outputs stored as artifacts. Not done: outputs are truncated with a note.
- **Tool discovery** (done)
  - Hidden tools.
  - A `tools.search` tool backed by an in-memory SQLite FTS5 (BM25) index.
  - Promotion with a TTL counted in turns.
- **New crate `sintra-skills`** (done except ClawHub and the weather builtin; see [skills.md](../skills.md))
  - SKILL.md loader with YAML/JSON frontmatter, the same name rules as picoclaw/OpenClaw, and 3-tier lookup.
  - Catalog block in the prompt; on-demand read of the full skill.
  - `/use`.
  - Installers for GitHub (owner/repo/path, tree/blob URLs) and ClawHub (search, metadata, zip download, refuse malware-flagged skills).
  - `skills.lock` with SHA-256.
  - Install is owner only and needs confirmation.
  - Builtins: skill-creator (weather is done as built-in tools, see [tools.md](../tools.md)).
- **Slack**: Socket Mode adapter in `sintra-channels/infrastructure/slack` (cargo feature `slack`); threads, files, slash command.
- **Provider extras**
  - Multiple keys per provider.
  - RPM limiter.
  - Reasoning/thinking level per provider.
  - More presets.
  - Parallel execution of Read-risk tool calls.
- **Hooks (minimal)**: an interceptor/approval trait in `sintra-agent`. External JSON-RPC process hooks are optional.
- **Dashboard and CLI**
  - Dashboard: Tools, Skills/Hub and MCP pages. Skills (without the hub) and MCP are done.
  - CLI: `sintra mcp add|list|show|test|remove`, `sintra skills list|search|install|remove`. Done except `skills search`.

**Libraries**
- MCP: `rmcp`.
- Slack: `slack-morphism` with hyper-rustls.
- Skills: a maintained YAML parser (`yaml_serde`, the YAML organization's successor of the archived `serde_yaml`, chosen), `zip` (deflate only), `sha2`.

**Pi 4 risks**
- Stdio MCP servers run via `npx`/`uvx` are each 50–100+ MB RSS (measured: about 165 MB for one `npx` server with its npm wrapper); documented in [mcp.md](../mcp.md#raspberry-pi).
- `rmcp` adds moderate code size.
- Skills may need `curl`, `gh` and similar on the host: `sintra status` should report missing binaries.

## P4: Voice and music (= M3 + M4): Sintra's core focus

**Deliverables**
- **M0 spikes first**
  - DAVE (Discord E2EE voice) receive.
  - Pi 4 STT/TTS benchmarks.
- **Cloud speech** in a new crate `sintra-audio` (or inside `sintra-speech`)
  - Whisper-compatible `/audio/transcriptions` clients (Groq, OpenAI, local whisper servers) and `/audio/speech` TTS.
  - Voice notes on Telegram and Discord are transcribed; replies can be sent as voice (`send_tts` tool or a per-person preference).
- **`sintra-speech` binary** (ADR 0003)
  - Transport for `sintra-speech-protocol`: a Unix socket with length-prefixed frames.
  - sherpa-onnx VAD (Silero), streaming STT (RU/EN models), keyword spotting.
  - Piper/VITS TTS through sherpa-onnx.
  - Profiles pi4/pi5/desktop already exist in config.
- **Discord voice** (`sintra-channels/infrastructure/discord/voice`)
  - songbird receive per SSRC → per speaker → 48 kHz to 16 kHz resample → speech process.
  - Wake names and addressing (already built), fast-path grammar before the LLM.
  - Clause-by-clause TTS from the P1 token stream, with prefetch.
  - Barge-in cancels playback and the turn.
  - Audience-aware private-memory rule.
- **Music** (`sintra-media/infrastructure`)
  - radio-browser source.
  - yt-dlp source (subprocess, SoundCloud/YouTube).
  - Local files with tags + FTS5.
  - Queue, mixer, ducking under TTS, volume ceiling.
  - Music-control tools for the LLM path.
- **Dashboard**: voice and music controls (now playing, queue, volume, who is in the voice channel).

**Libraries**
- Discord: `songbird` (serenity driver).
- Audio pipeline: `symphonia` (decode), `rubato` (resample), `ogg` + `audiopus`/`opus` (Ogg/Opus voice notes), `lofty` (tags).
- Speech: `sherpa-onnx` (already declared).
- External: `yt-dlp`, `ffmpeg` binaries.

**Pi 4 risks**
- RAM: STT model 100–300 MB plus TTS 60–120 MB. Several concurrent speakers multiply the STT streams: cap them (the profile already has stream counts).
- CPU: streaming STT for 2–3 speakers plus Opus encode/decode is near the limit of the four A72 cores. Benchmark in M0 and fall back to cloud ASR.
- Cross-compile:
  - onnxruntime is a prebuilt shared lib for aarch64 glibc; ship it next to the binary (rpath). This rules out static musl for `sintra-speech`.
  - libopus builds from source through `audiopus_sys` (cmake); check it with `zig cc`, otherwise link the system `libopus` from a sysroot.
- DAVE receive support in the Rust stack is the biggest unknown: that is why the spike comes first.
