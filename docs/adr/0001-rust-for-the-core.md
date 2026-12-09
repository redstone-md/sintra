# 0001. Rust for the whole core

- Status: accepted
- Date: 2026-12-09

## Context
Sintra must run on a Raspberry Pi 4 with 4 GB next to speech models and a music
pipeline, and Discord voice must work with DAVE end-to-end encryption, which
Discord has required since 1 March 2026. Go, Rust, TypeScript and Python were
compared.

- Rust: `songbird` 0.6.1 receives and decrypts DAVE per user with `davey`, a pure
  Rust implementation. No C++ is needed.
- Go: `disgo` supports DAVE only through `godave`, a CGO binding to Discord's
  C++ libdave. `discordgo` has no DAVE support.
- TypeScript and Python: 3-10 times the idle RAM and garbage-collection pauses in
  the audio path.

## Decision
Write the core in Rust (tokio): one `sintra` binary holds the agent, every
channel and the Discord voice connection. Local speech runs in a second Rust
binary, `sintra-speech` (ADR 0003).

## Consequences
- Lowest RAM and no GC jitter in the audio path; a single binary per target.
- The Discord gateway and voice connection share one process, so the riskiest
  integration (DAVE receive) has no cross-process handshake.
- There is no official Anthropic SDK for Rust. Sintra has its own thin client over
  `reqwest`, shared with the OpenAI-compatible client.
- Rust raises the bar for contributors. Extensions do not need Rust: MCP servers,
  skills and external channel processes can be written in any language.
