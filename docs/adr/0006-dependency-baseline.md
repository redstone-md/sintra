# 0006. Dependency baseline

- Status: accepted
- Date: 2026-12-09

## Context
The dependency tree for all planned features has about 780 crates. Versions and
features were checked on crates.io in December 2026, and the tree was compiled
with `cargo check`.

## Decision
Pin the versions in `[workspace.dependencies]` of the root `Cargo.toml`. Rules:

- TLS: rustls with the ring provider only. reqwest 0.13 uses `rustls-no-provider`,
  because its default pulls aws-lc-rs, which needs cmake and is slow to build on
  aarch64. The binary will install the ring provider at startup once the first
  HTTP client lands.
- Server-sent events: `eventsource-stream`; `reqwest-eventsource` is tied to
  reqwest 0.12.
- Do not depend on `davey` directly: `songbird` 0.6.1 needs `davey` 0.1.x.
- Symphonia codec features must target `symphonia` 0.5.x, the version `songbird`
  uses.
- librespot is pinned to a git commit on its `dev` branch (ADR 0005) and needs
  `vergen` pinned to 9.0.6 in `Cargo.lock`.
- `jiff` for time; `toml` with serde for `sintra.toml` (no `config` or `figment`
  layer); `opus2` rather than `audiopus` once voice lands.
- Minimum Rust 1.89.

## Consequences
- Two reqwest versions remain (serenity, songbird and teloxide use 0.12), plus
  several tokio-tungstenite versions. Binary size grows a little. The Discord
  adapter names serenity's reqwest 0.12 as `reqwest-serenity` to give its
  HTTP client timeouts.
- rustls 0.23.48 deprecates the ring provider because it has no post-quantum
  key exchange. Sintra accepts that for now (`#[allow(deprecated)]` in
  `sintra serve`); revisit when aws-lc-rs builds on aarch64 without cmake.
- `sherpa-onnx-sys` downloads prebuilt libraries at build time unless
  `SHERPA_ONNX_LIB_DIR` or `SHERPA_ONNX_ARCHIVE_DIR` is set. The pin moved to
  1.13.8 with shared libraries (ADR 0008).
