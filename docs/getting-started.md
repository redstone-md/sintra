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

Chats are stored in `sintra.db` beside the configuration (`--db` to move it).
`sintra chat` keeps a conversation when given a session name:

```bash
./target/release/sintra chat --config configs/sintra.example.toml --session test "Запомни число 7"
./target/release/sintra chat --config configs/sintra.example.toml --session test "Какое число?"
```

## Let people in

Channels answer only people listed in `acl.toml` beside `sintra.toml`:

```bash
cp configs/acl.example.toml configs/acl.toml   # then put your own account ids in it
```

Switch a channel on in `sintra.toml` (`[channels.telegram] enabled = true`),
set its token (`export TELEGRAM_BOT_TOKEN=...` or in the dashboard) and run
`sintra serve`. The state shows in `/api/v1/status`. A message from an account
`acl.toml` does not list is ignored and logged at `info` as
`account=telegram:<id>`; run with `SINTRA_LOG=info` to see it and copy the id.
Setting up the bots: [channels.md](channels.md#telegram) for Telegram and
[channels.md](channels.md#discord) for Discord. Details:
[configuration.md](configuration.md#channels).

## Checks before a commit

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Install from a release

Each release carries `sintra-<tag>-x86_64-unknown-linux-gnu.tar.gz`,
`sintra-<tag>-aarch64-unknown-linux-gnu.tar.gz` and `SHA256SUMS`. An archive
holds `sintra`, the built dashboard in `web/`, `configs/sintra.example.toml`,
`configs/acl.example.toml`,
the licence and the READMEs. The binaries need glibc 2.31 or newer
(Raspberry Pi OS 11 and later, 64-bit).

```bash
gh release download --repo redstone-md/sintra --pattern '*aarch64*' --pattern SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf sintra-*-aarch64-unknown-linux-gnu.tar.gz
cd sintra-*-aarch64-unknown-linux-gnu
export SINTRA_GATEWAY_TOKEN=$(openssl rand -hex 32)
./sintra serve --config configs/sintra.example.toml --web-dir web
```

## Running on a server

A machine with 8 or more hardware threads and 16 GB or more, such as a Ryzen 5
3600X with 32 GB under Debian 13, can run the `server` profile: up to 16
speakers decoded at once, a second pass with GigaAM v3 and Parakeet TDT 0.6B
for the final transcript, and Supertonic voices ([speech.md](speech.md#profiles)).
In `sintra.toml`:

```toml
profile = "server"

[speech]
locales = ["ru", "en"]
default_locale = "ru"
# The server defaults, written out; omit any of these to keep the default.
# stt = { ru = "zipformer-ru-small", en = "zipformer-en-large" }
# second_pass = true
# second_pass_stt = { ru = "gigaam-v3-ru", en = "parakeet-tdt-0.6b-v3" }
# tts = { ru = "supertonic-ru-f3", en = "supertonic-en-f1" }
```

`profile = "auto"` chooses `server` on such a machine as well and logs the
choice. Then fetch the models (1.12 GB, SHA-256 checked) and check a turn:

```bash
sintra-speech -c sintra.toml models download
sintra-speech -c sintra.toml models verify
sintra-speech -c sintra.toml say --locale ru -o ru.wav "Синтра, включи джаз"
sintra voice-test -c sintra.toml --locale ru --reply-out reply.wav ru.wav
```

The engine takes about 1.4 GB of memory with both languages and the two
default voices loaded.

## Building for a Raspberry Pi

Cross-compile from an x86-64 machine the way the release workflow does:

```bash
pip install cargo-zigbuild
rustup target add aarch64-unknown-linux-gnu
cargo zigbuild --release -p sintra --target aarch64-unknown-linux-gnu.2.31
cargo zigbuild --release -p sintra-speech --target aarch64-unknown-linux-gnu.2.31
```

Copy `sintra-speech` together with `libsherpa-onnx-c-api.so` and
`libonnxruntime.so` from `target/aarch64-unknown-linux-gnu/release/`: the
binary loads them from its own directory ([speech.md](speech.md#native-libraries)).

Building on the Pi itself works but is slow.

## Making a release

CI runs only in `.github/workflows/release.yml`, for tags `v*` or a manual run;
pushes and pull requests start nothing. Run the checks above locally before
pushing. To release:

1. Set `version` in `[workspace.package]` of `Cargo.toml` and move the
   `Unreleased` entries in `CHANGELOG.md` under the new version.
2. Commit, then `git tag v0.2.0 && git push origin main v0.2.0`.

The workflow refuses a tag that differs from the Cargo version. A tag with a
hyphen (`v0.2.0-rc.1`) is published as a pre-release. A manual run builds the
archives as workflow artifacts without publishing.
