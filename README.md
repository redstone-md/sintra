<div align="center">

<img src="docs/assets/banner.svg" alt="Sintra" width="100%">

**English** · [Русский](README.ru.md)

[![Release](https://img.shields.io/github/v/release/redstone-md/sintra?include_prereleases&label=release)](https://github.com/redstone-md/sintra/releases)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)
[![Rust 1.89+](https://img.shields.io/badge/rust-1.89%2B-orange)](rust-toolchain.toml)

Sintra is an open-source, self-hosted AI assistant that sits in your Discord
voice channel, Telegram and Slack, listens when you call it by name, plays music
and changes the volume on command, and uses MCP servers and skills to get things
done. It is written in Rust and built to run on a Raspberry Pi 4 with 4 GB of
RAM, with speech recognition and synthesis on the Pi itself.

</div>

> **Status:** early development. The agent answers in the terminal and the web
> dashboard through real LLM providers with tools and the access policy, and
> keeps chat history in SQLite; the Russian and English command grammars work.
> Sintra answers in Telegram and Discord text, with people and access in
> `acl.toml`. `sintra-speech` recognizes and speaks Russian and English
> locally; Discord voice and music playback are in progress;
> see the [roadmap](docs/architecture.md#roadmap).

## Table of contents

- [Features](#features)
- [Quick start](#quick-start)
- [Usage](#usage)
- [Configuration](#configuration)
- [Project structure](#project-structure)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)

## Features

- **Lives in Discord voice:** `/join` (or following the owner) brings it into
  a voice channel; it knows who is speaking by their Discord account, ignores
  people `acl.toml` does not list, answers out loud and stops when you talk
  over it. Voice is end-to-end encrypted (DAVE) through songbird.
- **Music like a smart speaker:** «Синтра, включи джаз» starts a jazz station
  from radio-browser.info; YouTube and SoundCloud play through yt-dlp;
  "louder", «чуть тише», «громкость сорок», «следующую» work without waiting for
  the LLM, also as `/play`, `/skip`, `/volume` in any Discord chat.
- **Russian and English as equals:** grammars, voices and speech models for both.
- **Runs on a Raspberry Pi 4:** local VAD, speech recognition and synthesis on
  four Cortex-A72 cores; the LLM is any OpenAI-compatible endpoint.
- **Free providers in a chain:** NVIDIA NIM, Gemini, Groq, OpenRouter or your own
  llama.cpp; on a rate limit Sintra moves to the next one and rests the failing
  one with a growing cooldown. Replies stream token by token, and long
  conversations are folded into a summary instead of being cut off.
- **Access control first:** people and their Telegram and Discord accounts are
  listed in `acl.toml`, strangers are ignored; roles, identity assurance and
  audience limits are checked before every tool call; denied tools are hidden
  from the model.
- **Remembers conversations:** chat history of the dashboard, the channels and
  the terminal is kept in one SQLite file and survives a restart.
- **Chat commands:** `/help`, `/clear`, `/stop`, `/context`, `/btw`, `/model`
  and `/status` are answered without the model, in Russian or English, and
  appear in the Telegram and Discord command menus
  ([docs/channels.md](docs/channels.md#commands)).
- **Private by default:** audio stays in RAM and is never written to disk unless
  you ask for a recording.
- **Extensible without Rust:** MCP servers and skills in any language.
- **Web dashboard:** every setting in the browser, served by the same binary:
  the LLM chain from 24 ready-made provider presets, models with their
  capabilities and prices from models.dev, keys, voice and music, Telegram
  and Discord bots with their live state, plus a phrase playground.

## Quick start

Release archives for Linux x86-64 and arm64 (Raspberry Pi 4/5, 64-bit OS) hold
the binary, the dashboard and an example config:

```bash
gh release download --repo redstone-md/sintra --pattern '*aarch64*' --pattern SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf sintra-*-aarch64-unknown-linux-gnu.tar.gz
cd sintra-*-aarch64-unknown-linux-gnu
./sintra check-config --config configs/sintra.example.toml
```

From source (Rust 1.89 or newer, Git):

```bash
git clone https://github.com/redstone-md/sintra.git
cd sintra
cargo build --release
./target/release/sintra check-config --config configs/sintra.example.toml
```

## Usage

See how Sintra understands a phrase:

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

The full list of music and volume commands is in [docs/music.md](docs/music.md).

Ask the agent through the LLM chain (put a key in the environment or set it in
the dashboard first):

```bash
export GROQ_API_KEY=...
./target/release/sintra chat --config configs/sintra.example.toml "Который час?"
```

Add `--session <name>` to keep the conversation in `sintra.db` and continue it
in the next call.

Let people in through the chat channels: copy
[configs/acl.example.toml](configs/acl.example.toml) to `acl.toml` beside
`sintra.toml`, put in their account ids and switch the channel on in
`[channels]` ([docs/configuration.md](docs/configuration.md#channels)). Telegram
and Discord bot setup, groups and finding your id:
[docs/channels.md](docs/channels.md).

In Discord, sit in a voice channel and type `/join`, then say «Синтра, включи
джаз» or type `/play jazz`. YouTube and SoundCloud need
[yt-dlp](https://github.com/yt-dlp/yt-dlp) on `PATH`. Speech runs on the
machine itself through `sintra-speech` at `[speech] socket`; with
`voice.speech_loopback = true` a stand-in answers with a tone instead
([docs/voice.md](docs/voice.md)).

Open the web dashboard (Node.js is needed only to build it):

```bash
npm --prefix web ci && npm --prefix web run build
export SINTRA_GATEWAY_TOKEN=$(openssl rand -hex 32)
./target/release/sintra serve --config configs/sintra.example.toml --web-dir web/dist
```

Then go to http://127.0.0.1:7400 and paste the token. See [docs/dashboard.md](docs/dashboard.md).

Run local speech (VAD, recognition and synthesis on this machine, no cloud):

```bash
cargo build --release -p sintra-speech
./target/release/sintra-speech models download     # pinned models, about 290 MB
./target/release/sintra-speech say --locale ru -o hi.wav "Привет, я Синтра."
./target/release/sintra-speech transcribe --locale ru hi.wav
./target/release/sintra-speech serve               # Unix socket from [speech]
```

See [docs/speech.md](docs/speech.md).

## Configuration

| Variable | Default | Description |
|---|---|---|
| `SINTRA_CONFIG` | `sintra.toml` | Path to the configuration file |
| `SINTRA_LOG` | unset | Log filter, for example `info` |
| `SINTRA_ACL` | `acl.toml` beside the config | People and access rules |
| `SINTRA_DB` | `sintra.db` beside the config | Chat history |
| `NVIDIA_API_KEY`, `GEMINI_API_KEY`, `GROQ_API_KEY` | — | Provider keys, named in `sintra.toml` |
| `TELEGRAM_BOT_TOKEN`, `DISCORD_BOT_TOKEN` | — | Bot tokens of the enabled channels |

The `[agent]` section of `sintra.toml` sets the tool-round limit, how many
messages a conversation keeps and when older ones are summarized. All options:
[docs/configuration.md](docs/configuration.md).

## Project structure

```
crates/
├── sintra/                  # binary: composition root and CLI
├── sintra-shared/           # errors, typed ids, locales
├── sintra-identity/         # principals, roles, acl.toml, tool gate
├── sintra-agent/            # agent loop, chat history in memory and SQLite
├── sintra-llm/              # providers over HTTP and the fallback chain
├── sintra-tools/            # tool port and ACL-aware registry
├── sintra-channels/         # channel port for Discord, Telegram, Slack, devices
├── sintra-host/             # channel messages to agent turns, channel supervisor
├── sintra-media/            # music sources, routing, genre dictionary
├── sintra-voice/            # addressing by name, fast-path command grammars
├── sintra-config/           # sintra.toml schema and hardware profiles
├── sintra-catalog/          # provider presets and the models.dev catalogue
├── sintra-gateway/          # HTTP API and static files for the web dashboard
├── sintra-speech-protocol/  # messages and framing between sintra and sintra-speech
└── sintra-speech/           # binary: local VAD, STT and TTS (sherpa-onnx), models
web/                         # web dashboard (React, shadcn/ui), built to static files
```

## Documentation

- [Architecture](docs/architecture.md)
- [Voice on a Raspberry Pi](docs/voice.md)
- [Local speech (`sintra-speech`)](docs/speech.md)
- [Music](docs/music.md)
- [Providers](docs/providers.md)
- [Web dashboard](docs/dashboard.md)
- [Getting started](docs/getting-started.md)
- [Chat channels](docs/channels.md)
- [Feature parity with picoclaw](docs/parity/README.md)
- [Configuration](docs/configuration.md)
- [Decisions (ADR)](docs/adr/)
- [Changelog](CHANGELOG.md)

## Contributing

1. Create a branch: `feature/short-description` ([Conventional Branch](https://conventional-branch.github.io/)).
2. Commit with [Conventional Commits](https://www.conventionalcommits.org/): `feat(voice): add a phrase`.
3. Run the checks: `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
4. Open a pull request into `main`.

Source files stay under 300 lines; the release workflow enforces it.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
