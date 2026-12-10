# Parity roadmap: P5–P9

[Overview](README.md) · [Matrix](matrix.md) · [Roadmap P1–P4](roadmap.md) · [Roadmap P5–P9](roadmap-later.md)

## P5: Memory and persona

**Deliverables**
- **Persona files**: workspace `SOUL.md` (personality, RU/EN), `USER.md` replaced by per-person profiles keyed by ACL people, reload on mtime.
- **New crate `sintra-memory`**
  - Facts table per person (and a household scope).
  - Tools `memory.save/search/forget`.
  - Daily notes.
  - FTS5 search.
  - Optional `sqlite-vec` embeddings when an embedder is configured.
- **Compaction**
  - Hierarchical summaries in SQLite (leaf → condensed).
  - Recall tools `history.grep` / `history.expand`, so detail lost to compaction can be recovered.
- **Session scoping**: per sender inside groups as an option.
- **Privacy rule**: memory marked private is never spoken when the audience is above 1.
- **Dashboard**: memory and session browser (view, edit, delete per person).

**Libraries**: `rusqlite` (bundled, FTS5 on), `sqlite-vec`.

**Pi 4 risks**
- Embeddings: run them through the API, or a small local model in the speech process. Do not load a second ONNX runtime into the core process.
- SD-card writes: batch the writes. WAL is already on.

## P6: Workspace tools and sandbox (owner power tools)

**Deliverables**
- **New crate `sintra-sandbox`**
  - Runs children with bubblewrap when available, otherwise Landlock rules plus rlimits and a redirected HOME/TMPDIR.
  - Used by exec, MCP stdio servers (when P3's `sintra-mcp` launches them) and hooks.
- **Workspace tools**
  - fs tools rooted in the workspace through `cap-std`; `read_file` in lines and bytes modes; `edit_file` returns a diff.
  - `exec`: background sessions, PTY, timeouts, output cap. Owner role with Account assurance and confirmation by default; deny regexes only as an extra layer.
- **Media and vision**
  - `send_file`.
  - Vision: image inputs in `sintra-llm` messages, `image_model` with fallbacks, `load_image`, a media store with TTL in `sintra-media` or a new `media` module.
- **Scheduler**: shell-command jobs, gated like exec.
- **Secrets**: `file://` secret references; optional `age`-encrypted secrets file.

**Libraries**
- Filesystem and processes: `cap-std`, `landlock`, `nix`, `portable-pty`, `regex`.
- Images: `image` (jpeg/png/webp features only, for downscaling), `base64`.
- Secrets: `age`.

**Pi 4 risks**
- bwrap needs unprivileged user namespaces; Pi OS allows them, but some hardened images do not. Report this in `sintra status`.
- `image` decode of large photos: downscale while streaming and cap pixels.

## P7: Agents, routing, proactive behaviour

**Deliverables**
- **Sub-agents**
  - `spawn` (async, reports to the origin chat), `spawn.status`, `subagent` (sync).
  - Limits on depth, concurrency, timeout and shared token budget.
  - `/subagents`.
- **Multi-agent**: optional agent list (persona/model/skills/workspace), dispatch rules by channel/chat/sender, `delegate`.
- **Model routing**: light/heavy routing with a rule classifier (length, code, attachments, tool history). Fits with the voice fast path: grammar → light model → primary.
- **Steering** for text: queue new messages and inject them between tool rounds; same mechanism as voice barge-in.
- **Heartbeat**: off by default; per owner; suppresses the `OK` token.
- **Hooks**: external process hooks over JSON-RPC stdio, run in the sandbox.

**Pi 4 risks**: only LLM cost and goroutine-style task count; low RAM.

## P8: Channel expansion

**Order by value for RU/EN users**
1. MQTT: Home Assistant and ESPHome, leading into M5.
2. VK: Bots Long Poll over plain `reqwest`, with real voice-message ASR, unlike picoclaw.
3. Matrix (feature-gated).
4. WhatsApp through an external bridge.
5. Slack/Teams output webhooks.
6. Named multi-instance channels.

**Libraries**: `rumqttc` (rustls), `matrix-sdk` (`rustls-tls`, SQLite store), plain `reqwest` for VK and webhooks.

**Pi 4 risks**
- `matrix-sdk` significantly increases compile time (cross-build in CI only) and binary size (keep it behind a feature, off in the default build).
- The WhatsApp bridge is a separate process (Go or Node, 50–150 MB).

## P9: Later / optional

- IRC, Delta Chat/email.
- I2C/SPI/serial tools behind a `hardware` feature: `linux-embedded-hal` or `i2cdev`, `spidev`, `serialport` with default features off to avoid libudev.
- Sintra as an MCP server.
- Self-evolution in draft-only mode.
- Gemini native, Azure, round-robin aliases, schema simplification, native search passthrough, split marker, ack reactions.
- PWA, membench-style recall eval.
- OpenClaw/picoclaw workspace import.
- M5: Spotify via librespot (opt-in, ADR 0005) and ESPHome satellites (speech protocol over the network, building on P4 and P8 MQTT).
