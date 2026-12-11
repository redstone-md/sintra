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

> **Status:** early development. Text chat (terminal, dashboard, Telegram,
> Discord) works with real LLM providers, tools, `acl.toml` and SQLite history.
> Local speech works on the machine itself in Russian and English, and
> `sintra voice-test` runs a whole voice turn without Discord. Discord voice and
> music are built but not yet tried on a live server, and nothing has been
> measured on a Raspberry Pi yet; see the [roadmap](docs/architecture.md#roadmap).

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

Works now:

- **Local speech, no cloud:** `sintra-speech` runs voice detection (Silero),
  streaming recognition (zipformer) and synthesis (Piper) through sherpa-onnx
  for Russian and English; `sintra serve` starts and restarts it. Recognition
  is biased toward the name «Синтра», which Russian now hears in 4 of 5
  synthesized commands; English still often loses a leading "Sintra".
- **Hardware profiles up to a server:** `pi4`, `pi5`, `desktop`, `server` or
  `auto`, the default, which detects the machine. `desktop` and `server` decode each finished utterance again with
  GigaAM v3 or Parakeet TDT, which hears the name in 29 of 32 Russian and 59
  of 64 English test commands at 1.5% and 5.3% WER; `server` also runs 16
  speakers at once and speaks with Supertonic 3 voices at 44.1 kHz
  ([docs/getting-started.md](docs/getting-started.md#running-on-a-server)).
- **Optional cloud finals:** with `[speech] final_recognizer = "nvidia"` and a
  free `NVIDIA_API_KEY`, the final text of each utterance comes from NVIDIA's
  hosted Whisper large-v3, falling back to the local text on any error. Off by
  default: when on, utterance audio leaves the machine.
- **A choice of voices:** 19 Piper `medium` voices (4 Russian, 15 English),
  3 Piper `high`, 20 Supertonic voices (10 Russian, 10 English) and 5 Russian
  Vosk voices, 19 of them Russian, with dataset licences checked; each person picks a voice and speed by voice
  («смени голос на Ирину», "speak faster") or `/voice`, rooms can have their
  own, and the dashboard downloads, previews and sets the defaults
  ([docs/voice.md](docs/voice.md#choosing-a-voice)).
- **Russian read like a person reads it:** numbers, dates, money, units,
  abbreviations and English brand names become words in the right case, ё
  is restored and word stress is placed by RUAccent before synthesis
  ([docs/speech.md](docs/speech.md#russian-text-front-end)).
- **Expressive speech:** the agent marks up spoken replies with mood,
  volume, pauses and sounds (`[радостно]`, `[whisper]`, `[пауза 400]`,
  `[звук:бадум-тсс]`); the core turns them into pace and loudness without
  touching the pitch, and `sintra voice-test --say` lets you hear them
  ([docs/voice.md](docs/voice.md#expressive-speech)).
- **Soundpad:** Sintra's own folder of meme sounds, played in voice rooms by
  the agent, `/sound bruh` or «Синтра, звук бадум-тсс»; new ones come from
  MyInstants, Freesound, a link or a file, levelled to the voice
  ([docs/soundpad.md](docs/soundpad.md)).
- **Recording:** «Синтра, начни запись» or `/record start` records a voice
  room as one Ogg Opus layer per person plus Sintra, music and effects, and a
  mix; everyone in the room is told, and anyone can stop it. Recordings play
  in the dashboard as a multitrack with mute, solo and volume per layer, or
  back into the room ([docs/recording.md](docs/recording.md)).
- **A voice turn without Discord:** `sintra voice-test ru.wav` feeds a recording
  through the Discord audio path and shows the transcript, whether Sintra was
  addressed, the fast command and the spoken reply
  ([docs/voice.md](docs/voice.md#running-on-a-raspberry-pi)).
- **Fast commands without the LLM:** «Синтра, включи джаз», "louder", «чуть
  тише», «громкость сорок», «следующую», and `/play`, `/skip`, `/volume` typed in
  Discord, in Russian and English ([docs/music.md](docs/music.md)).
- **Free providers in a chain:** NVIDIA NIM, Gemini, Groq, OpenRouter or your own
  llama.cpp; on a rate limit Sintra moves to the next one and rests the failing
  one with a growing cooldown. The history each reply carries is sized from
  the model's context window on models.dev, and long conversations are folded
  into a summary in the background, keeping standing requests such as a tone
  or a mode, instead of being cut off.
- **ChatGPT account as a provider:** sign in with a ChatGPT Plus or Pro plan
  (`sintra auth login chatgpt`, a device code for a headless Pi, or from the
  dashboard) and use its Codex models without an API key
  ([docs/chatgpt.md](docs/chatgpt.md)).
- **Access control first:** people and their Telegram and Discord accounts are
  listed in `acl.toml`, strangers are ignored; roles, identity assurance and
  audience limits are checked before every tool call; denied tools are hidden
  from the model. The dashboard's Users page adds people, links accounts
  (including ones that just wrote), edits roles and rules and applies them
  without a restart ([docs/users.md](docs/users.md)).
- **Everyday helpers:** web search (SearXNG, Brave, Tavily or DuckDuckGo
  without a key) and reading pages behind a private-network guard, weather
  from Open-Meteo, a calculator with units, currency rates, personal notes
  and lists («добавь молоко в список покупок») and the time in other cities,
  with short replies in Russian or English ([docs/tools.md](docs/tools.md)).
- **Remembers conversations:** chat history of the dashboard, the channels and
  the terminal is kept in one SQLite file and survives a restart.
- **Remembers you:** «запомни, что я живу в Казани» makes Kazan your weather
  city; facts, the name to use, «ты» or «вы», tone and reply length are kept
  per person and shape every reply to that person only. Passwords and card
  numbers are refused, the assistant's name and character are set once, and
  everything stays on the device except the prompt to your LLM provider.
  Voice, Telegram, Discord and the dashboard share one memory and see what
  you said lately in the others
  ([docs/memory.md](docs/memory.md)).
- **Chat commands:** `/help`, `/clear`, `/stop`, `/context`, `/btw`, `/model`,
  `/status`, `/reminders`, `/memory` and `/profile` are answered without the model, in Russian or English, and
  appear in the Telegram and Discord command menus
  ([docs/channels.md](docs/channels.md#commands)).
- **MCP servers:** tools of any Model Context Protocol server over stdio or
  streamable HTTP, under the same access rules; large tool sets stay hidden
  until `tools.search` finds them ([docs/mcp.md](docs/mcp.md)).
- **Skills:** `SKILL.md` skills in the Claude and OpenClaw format, listed in the
  prompt and loaded on demand, `/use <skill>`, installed from GitHub with a
  SHA-256 lock, or written and edited on the dashboard with a Markdown
  preview. A loaded skill stays on in its conversation until someone turns it
  off ([docs/skills.md](docs/skills.md)).
- **Web dashboard:** every setting in the browser, served by the same binary:
  the LLM chain from 25 ready-made provider presets, models with their
  capabilities and prices from models.dev, keys, voice and music, Telegram
  and Discord bots with their live state, scheduled jobs, each person's
  memory and profile, the persona, plus a phrase
  playground; a sidebar grouped by task with live counts, a Channels page,
  light and dark themes, Russian and English, and a Ctrl+K command menu.
- **Live monitoring:** CPU and memory by process (Sintra, the speech
  engine, Chrome, ffmpeg, yt-dlp, MCP servers), p50/p90/p99 of every stage
  of a reply, LLM providers and tools compared, errors and fallbacks, what
  runs right now and a waterfall of each recent turn, streamed to the
  dashboard every second; optional Prometheus `/metrics`. No message text is
  recorded ([docs/metrics.md](docs/metrics.md)).
- **Builds for a Raspberry Pi 4:** `sintra` and `sintra-speech` cross-compile
  for 64-bit Raspberry Pi OS; voice audio stays in memory and is never written
  to disk.

Built, not yet tried on a live Discord server:

- **Discord voice:** `/join` (or following the owner) brings Sintra into a
  voice channel; it streams only people `acl.toml` lists, answers out loud,
  ducks music while it speaks and stops when you talk over it. Commands act
  only on the voice channel you sit in, and a reply it cannot speak comes to
  you by direct message, never to the channel's chat. DAVE encryption comes
  from songbird.
- **Conversation:** after a reply you go on without the name for a few
  seconds; «Синтра, давай поболтаем» turns on chat mode for the room until
  «хватит болтать». Talking over a reply stops it and cancels the answer
  (what was heard stays in the history), «стоп» only silences it, and replies
  are spoken sentence by sentence as the model writes them
  ([docs/voice.md](docs/voice.md#conversation)).
- **Music:** internet radio from radio-browser.info (a search for «джаз» and
  a station switch were tried live), YouTube, SoundCloud and links through
  yt-dlp; Spotify links play the same track from SoundCloud or YouTube.
  Requests answer at once and play when found.
- **State survives restarts:** after a crash or `systemctl restart`, Sintra
  goes back into the voice channel if people are still there and brings back
  the queue, the position of the current track and the volume; `/leave`
  forgets it ([docs/voice.md](docs/voice.md#state-across-restarts)).

- **Timers, alarms and reminders:** «поставь таймер на 5 минут» or "set a
  timer for 10 minutes" is answered at once without the LLM; «напомни завтра
  в 9 позвонить маме», alarms on weekdays and agent tasks such as "every
  morning at 8 tell me the weather" go through the model. Sintra writes back
  in the same Telegram or Discord chat, a direct message, or says it in the
  voice room after a chime. Jobs survive restarts
  ([docs/scheduler.md](docs/scheduler.md)).
- **Watches:** "watch the chess board and tell me when I move" makes Sintra
  poll the page or its API and speak up on its own when it changes, in the
  same chat or voice room; with `http.request` it can make its own move
  ([docs/watch.md](docs/watch.md)).
- **Built-in browser:** Sintra drives a real Chrome or Firefox with a
  persistent profile to play browser games with you, use web apps and read
  script-heavy pages, reading each page as short text with numbered buttons;
  boards without buttons (chessground, canvas games) are read as element
  boxes and played with real pointer clicks and drags; a watch on her tab lets her answer the other players' moves. No stealth
  tricks on either engine: when a site shows a CAPTCHA or Cloudflare check,
  you pass it once in the dashboard's live view
  ([docs/browser.md](docs/browser.md)).
- **Lichess:** Sintra plays chess on Lichess from her own BOT account through
  the official Bot API, never from a normal account in the browser. Known
  players' challenges are announced or accepted, and when it is her move she
  gets a turn, plays and says the opponent's move and her reply in the chat
  or voice room ([docs/lichess.md](docs/lichess.md)).

Planned:

- Speed and memory measured on a real Pi 4.
- A wake word, telling Russian from English by sound, and replies spoken while
  the LLM is still writing.
- Local music files, Spotify, MCP servers and skills, smart-speaker satellites.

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
[yt-dlp](https://github.com/yt-dlp/yt-dlp) and `ffmpeg` on `PATH`. Speech runs on the
machine itself: `sintra serve` starts `sintra-speech` and talks to it over
`[speech] socket`; with `voice.speech_loopback = true` a stand-in answers with
a tone instead ([docs/voice.md](docs/voice.md)).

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
./target/release/sintra-speech models download     # pinned models, about 290 MB (1.1 GB for profile = "server")
./target/release/sintra-speech say --locale ru -o hi.wav "Привет, я Синтра."
./target/release/sintra-speech transcribe --locale ru hi.wav
./target/release/sintra-speech diagnose --locale ru hi.wav   # levels, turns, text per stage
./target/release/sintra-speech serve               # Unix socket from [speech]
```

Try a whole voice turn without Discord (`sintra` starts the engine itself):

```bash
./target/release/sintra-speech say --locale ru -o ru.wav "Синтра, включи джаз"
./target/release/sintra voice-test --locale ru --reply-out reply.wav ru.wav
```

Optional: final transcripts from NVIDIA's hosted Whisper large-v3 (sends
utterance audio to NVIDIA; get a free `nvapi-` key at
[build.nvidia.com](https://build.nvidia.com/openai/whisper-large-v3)):

```bash
export NVIDIA_API_KEY=nvapi-PLACEHOLDER
./target/release/sintra-speech cloud --locale ru ru.wav   # text and round trip
# then set [speech] final_recognizer = "nvidia" and restart
```

See [docs/speech.md](docs/speech.md).

## Configuration

| Variable | Default | Description |
|---|---|---|
| `SINTRA_CONFIG` | `sintra.toml` | Path to the configuration file |
| `SINTRA_LOG` | unset | Log filter, for example `info` |
| `SINTRA_ACL` | `acl.toml` beside the config | People and access rules |
| `SINTRA_DB` | `sintra.db` beside the config | Chat history |
| `NVIDIA_API_KEY`, `GEMINI_API_KEY`, `GROQ_API_KEY` | — | Provider keys, named in `sintra.toml`; `NVIDIA_API_KEY` also serves cloud final transcripts |
| `TELEGRAM_BOT_TOKEN`, `DISCORD_BOT_TOKEN` | — | Bot tokens of the enabled channels |
| `BRAVE_API_KEY`, `TAVILY_API_KEY` | — | Optional web search keys |

The `[agent]` section of `sintra.toml` sets the tool-round limit, how much
history a reply carries (sized from the model's context window by default)
and when older messages are summarized. All options:
[docs/configuration.md](docs/configuration.md).

## Project structure

```
crates/
├── sintra/                  # binary: composition root and CLI
├── sintra-shared/           # errors, typed ids, locales
├── sintra-identity/         # principals, roles, acl.toml, tool gate
├── sintra-agent/            # agent loop, chat history in memory and SQLite
├── sintra-llm/              # providers over HTTP and the fallback chain
├── sintra-tools/            # tool port, ACL-aware registry, built-in tools
├── sintra-channels/         # channel port for Discord, Telegram, Slack, devices
├── sintra-host/             # channel messages to agent turns, channel supervisor
├── sintra-media/            # music sources, routing, genre dictionary
├── sintra-soundpad/         # meme sounds: index, matching, loudness, internet sources
├── sintra-recording/        # voice-room recordings: layers, mix, manifest, retention
├── sintra-voice/            # addressing by name, fast-path command grammars
├── sintra-scheduler/        # timers, alarms, reminders, scheduled agent tasks, watches
├── sintra-browser/          # built-in browser: Chrome over DevTools or Firefox over BiDi, tabs, snapshots, live view
├── sintra-lichess/          # Lichess Bot API: challenges, games, moves, turns on Sintra's move
├── sintra-memory/           # long-term facts and profiles per person
├── sintra-metrics/          # load and latency series, turn traces, live activity feed
├── sintra-config/           # sintra.toml schema and hardware profiles
├── sintra-catalog/          # provider presets and the models.dev catalogue
├── sintra-gateway/          # HTTP API and static files for the web dashboard
├── sintra-speech-protocol/  # messages and framing between sintra and sintra-speech
├── sintra-riva/             # NVIDIA Riva ASR gRPC client (hosted Whisper finals)
└── sintra-speech/           # binary: local VAD, STT and TTS (sherpa-onnx), models
web/                         # web dashboard (React, shadcn/ui), built to static files
```

## Documentation

- [Architecture](docs/architecture.md)
- [Voice on a Raspberry Pi](docs/voice.md)
- [Local speech (`sintra-speech`)](docs/speech.md)
- [Music](docs/music.md)
- [Everyday tools](docs/tools.md)
- [Providers](docs/providers.md)
- [ChatGPT account](docs/chatgpt.md)
- [Web dashboard](docs/dashboard.md)
- [MCP servers](docs/mcp.md)
- [Skills](docs/skills.md)
- [Users and roles](docs/users.md)
- [Getting started](docs/getting-started.md)
- [Chat channels](docs/channels.md)
- [Timers, alarms and reminders](docs/scheduler.md)
- [Watches](docs/watch.md)
- [Soundpad](docs/soundpad.md)
- [Recording](docs/recording.md)
- [Built-in browser](docs/browser.md)
- [Lichess](docs/lichess.md)
- [Metrics and monitoring](docs/metrics.md)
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
