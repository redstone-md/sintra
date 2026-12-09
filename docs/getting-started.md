# Getting started

Sintra is at an early stage: the domain model, the fast-path grammars and the CLI
work; channels and speech are being built (see the roadmap in
[architecture.md](architecture.md)).

## Prerequisites

- Rust 1.89 or newer (`rustup` installs the stable toolchain set in `rust-toolchain.toml`).
- Git.

## Build and test

```bash
git clone https://github.com/redstone-md/sintra.git
cd sintra
cargo build --release
cargo test --workspace
```

## Try it

Check a configuration file:

```bash
./target/release/sintra check-config --config configs/sintra.example.toml
```

See how a phrase is understood:

```bash
./target/release/sintra parse "Синтра, включи джаз на радио"
```

```json
{
  "addressed": true,
  "text": "включи джаз на радио",
  "fast_intent": { "Play": { "text": "джаз", "source": "radio" } }
}
```

Start the HTTP gateway for the web dashboard:

```bash
export SINTRA_GATEWAY_TOKEN=$(openssl rand -hex 32)
./target/release/sintra serve --config configs/sintra.example.toml
curl -H "Authorization: Bearer $SINTRA_GATEWAY_TOKEN" http://127.0.0.1:7400/api/v1/status
```

Add `--web-dir <path>` to serve the built dashboard from the same address.
Routes and flags: [architecture.md](architecture.md#gateway),
[configuration.md](configuration.md#sintra-serve).

## Checks before a commit

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Building for a Raspberry Pi

CI builds and tests `aarch64-unknown-linux-gnu` on native arm64 runners
(`.github/workflows/ci.yml`). Building on the Pi itself works but is slow;
release archives for arm64 come with the first release.
