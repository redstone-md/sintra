# Configuration

Sintra reads one TOML file, `sintra.toml`. The path comes from `--config` or the
`SINTRA_CONFIG` environment variable. Start from
[configs/sintra.example.toml](../configs/sintra.example.toml).

Keys never go in the file: a provider names its key in `api_key_env`. Sintra
looks the name up in the process environment first, then in
`sintra.secrets.toml` next to the configuration, where the web dashboard stores
keys (mode 0600). Saving from the dashboard rewrites `sintra.toml` without its
comments. See [ADR 0007](adr/0007-dashboard-writes-config-and-keys.md).

## Environment variables

| Variable | Default | Description |
|---|---|---|
| `SINTRA_CONFIG` | `sintra.toml` | Path to the configuration file |
| `SINTRA_SECRETS` | `sintra.secrets.toml` beside the config | Secrets file for keys and bot tokens |
| `SINTRA_ACL` | `acl.toml` beside the config | People and access rules ([`acl.toml`](#acltoml)) |
| `SINTRA_DB` | `sintra.db` beside the config | SQLite database with chat history |
| `SINTRA_GATEWAY_TOKEN` | — | Bearer token for `sintra serve`, at least 32 characters; required by that command |
| `SINTRA_LOG` | unset (errors only) | Log filter, for example `info` or `sintra_llm=debug` |
| Provider key variables | — | Named by `llm.providers[].api_key_env`, for example `NVIDIA_API_KEY`; win over the secrets file |
| `NVIDIA_API_KEY` | — | Also the key of cloud final transcripts when `[speech] final_recognizer = "nvidia"`; read by `sintra-speech` at start ([`[speech]`](#speech)) |
| `TELEGRAM_BOT_TOKEN`, `DISCORD_BOT_TOKEN` | — | Bot tokens of the [channels](#channels); win over the secrets file |
| `BRAVE_API_KEY*`, `TAVILY_API_KEY*` | — | Web search keys named in [`[tools.web]`](#toolsweb); win over the secrets file |
| `LICHESS_TOKEN` | — | Lichess personal API token with the `bot:play` scope ([`[lichess]`](#lichess)); wins over the secrets file and is never logged |
| `FREESOUND_API_KEY` | — | Free [Freesound](https://freesound.org/apiv2/apply) API key for soundpad searches ([soundpad.md](soundpad.md#from-the-internet)); wins over the secrets file |
| `GITHUB_TOKEN` | — | Optional, for `sintra skills install`: higher GitHub API limits and private repositories ([skills.md](skills.md)) |
| `XDG_DATA_HOME` | `~/.local/share` | Installed skills go to `$XDG_DATA_HOME/sintra/skills` |
| Names in `${...}` of `[[mcp.servers]]` | — | Secrets of MCP servers ([mcp.md](mcp.md)); win over the secrets file |

## `profile`

| Value | Hardware | Parallel STT decodes | STT threads | TTS threads | `tts_memory_mb` | Second pass | Models |
|---|---|---|---|---|---|---|---|
| `pi4` | Raspberry Pi 4, 4 GB | 2 | 1 | 2 | 300 | off | small streaming, Piper `medium` |
| `pi5` | Raspberry Pi 5 | 4 | 1 | 3 | 600 | off | small streaming, Piper `medium` |
| `desktop` | x86_64 or Apple Silicon, 4-8 cores, 8 GB+ | 8 | 2 | 4 | 1500 | on | small streaming, GigaAM v3 and Parakeet 110M second pass, Vosk `vosk-ru-m1` and Piper `medium` |
| `server` | 8+ hardware threads, 16 GB+ | 16 | 2 | 4 | 4000 | on | larger English streaming, GigaAM v3 and Parakeet 0.6B v3 second pass, Supertonic voices |
| `auto` (default) | detected when the engine starts | | | | | | |

Parallel decodes cap how many speakers' audio is decoded at the same moment in
`sintra-speech`, second-pass decodes included; more speakers wait a few frames
in their queue. STT threads apply per stream and per second-pass decode.

`auto` reads the board name from the device tree (`Raspberry Pi 5` gives
`pi5`, any other Raspberry Pi `pi4`), else counts hardware threads and
`MemTotal` from `/proc/meminfo`: 8 or more threads and 15 GB or more give
`server`, 4 or more threads and 7 GB or more `desktop`, anything smaller
`pi4`. The choice is logged at INFO (`profile auto-detected`). Outside Linux
the memory is unknown and `auto` gives `pi4`. Models per profile are listed in
[speech.md](speech.md#profiles). Name a profile to pin it, for example `pi4`
on a small x86 box that should not load the larger models.

## `[[llm.providers]]`

Tried in order; see [providers.md](providers.md).

| Key | Required | Description |
|---|---|---|
| `name` | yes | Name for logs, unique |
| `preset` | no | Catalogue preset it was created from, such as `groq`; lets the dashboard list models |
| `kind` | yes | `openai-compatible`, `anthropic` or `chatgpt` |
| `base_url` | yes | API base URL |
| `model` | yes | Model id at that provider |
| `api_key_env` | no | Name of the key; omit for keyless local servers and `chatgpt`. Bot tokens and names starting with `BRAVE_API_KEY` or `TAVILY_API_KEY` are refused |
| `context_window` | no | The model's context window in tokens, 1024 to 10000000, when models.dev does not know it or this endpoint serves less, such as a local server started with a smaller window. Sizes the history with `agent.context_budget = "auto"` |

A `chatgpt` provider uses the account signed in with `sintra auth login
chatgpt`; its `base_url` must be `https://chatgpt.com/backend-api/codex`, so
the account's tokens cannot be sent elsewhere. See [chatgpt.md](chatgpt.md).

## `[agent]`

Read at start; restart after changing it.

| Key | Default | Description |
|---|---|---|
| `max_tool_rounds` | `6` | Rounds of tool calls in one turn before the model must answer in text, 1 to 30 |
| `history_messages` | `40` | Messages kept per conversation, 4 to 500; an upper bound beside the token budget, and older messages are summarized before they would be dropped |
| `context_budget` | `"auto"` | Estimated history tokens a turn may carry. `"auto"` sizes it from the answering model's context window ([agent.md](agent.md#context-budget-and-summaries)); a number, 500 to 1000000, fixes it. Past it, older messages are summarized before the turn |
| `context_percent` | `50` | Share of the window, after the reserved reply, that `"auto"` gives to the prompt, tools and history, 10 to 90 |
| `default_context_window` | `32768` | Window assumed when neither the provider's `context_window` nor models.dev knows the model's, 2048 to 10000000 |
| `soft_compact_percent` | `75` | After a turn, older messages are summarized in the background once the history passes this share of the budget or of `history_messages`; 30 to 95, `0` turns it off |
| `summary_keep_messages` | `10` | Latest messages a summary keeps word for word, 2 to 100 and below `history_messages` |
| `active_skills_chars` | `6000` | Most characters of switched-on skills' instructions added to each prompt, 500 to 50000; a longer skill is shortened with a note ([skills.md](skills.md#active-skills)) |

`summary_after_tokens`, the fixed threshold of earlier versions, is still
read so older files load, but it is ignored and dropped on the next save; set
`context_budget` to a number for a fixed budget.

### `[agent.persona]`

Who the assistant is for everyone. Read on every turn, so a dashboard save
applies at once. A person's own tone (`profile.set`, the Memory page)
replaces `tone` for that person ([memory.md](memory.md)).

| Key | Default | Description |
|---|---|---|
| `name` | `"Sintra"` | The assistant's name, up to 40 characters, not empty |
| `personality` | `""` | Its character, added to the system prompt, up to 1000 characters |
| `tone` | `""` | Default reply tone, such as "friendly and to the point", up to 200 characters; empty keeps the built-in brief style |

## `[memory]`

Long-term facts and profiles per person ([memory.md](memory.md)). `enabled`
applies after a restart; the other keys apply to the next turn.

| Key | Default | Description |
|---|---|---|
| `enabled` | `true` | The memory tools, `/memory` and `/profile`, and the per-person prompt block; off, the persona still applies |
| `max_facts_per_person` | `100` | Facts one person keeps, 10 to 1000; when full, the oldest inferred fact makes room |
| `prompt_budget_chars` | `1200` | Longest notes block added to one turn, 200 to 8000 characters |
| `prompt_facts` | `8` | Facts matching the message added to the block besides keyed and pinned ones, 0 to 50 |
| `auto_remember` | `false` | `false`: store only what a person asks to remember. `true`: the model may also store stable facts a person states about themselves |
| `shared_context` | `true` | Each turn also sees the speaker's latest messages from their other conversations (voice room, Telegram, Discord, dashboard); off, nothing new is logged ([memory.md](memory.md#shared-context-across-conversations)) |
| `shared_context_messages` | `8` | Most such messages per turn, 1 to 40 |
| `shared_context_hours` | `12` | How far back they reach, 1 to 168 hours; the log keeps a week |
| `shared_context_chars` | `1000` | Longest block of them in one turn, 200 to 4000 characters |
| `shared_context_in_groups` | `"owner"` | When several people read or hear the reply (a group chat, a voice room with others): `never` adds nothing, `owner` only the owner's other conversations, `everyone` every speaker's |

## `[tools]`

The everyday tools: web search and pages, weather, calculator and currencies,
notes and lists, world clock ([tools.md](tools.md)). A change of `groups`
applies after a restart; the other settings apply to the next call.

| Key | Default | Description |
|---|---|---|
| `groups` | `["web", "weather", "calc", "notes", "clock"]` | Tool groups the agent gets, no repeats; `[]` leaves only `time.now` |

### `[tools.web]`

| Key | Default | Description |
|---|---|---|
| `search_providers` | `["searxng", "brave", "tavily", "duckduckgo"]` | Search providers in the order they are tried, no repeats; one that is not set up, fails or finds nothing hands over to the next |
| `searxng_url` | unset | Base URL of a SearXNG instance with the JSON format enabled; `searxng` is skipped without it |
| `brave_keys` | `["BRAVE_API_KEY"]` | Names of the Brave Search keys, each starting with `BRAVE_API_KEY`, at most 8; used in turn |
| `tavily_keys` | `["TAVILY_API_KEY"]` | Names of the Tavily keys, each starting with `TAVILY_API_KEY`, at most 8; used in turn |
| `max_results` | `5` | Results per search, 1 to 10 |
| `fetch_max_bytes` | `2000000` | Largest page `web.fetch` downloads, 16384 to 10000000 bytes; a longer page is cut |
| `fetch_max_chars` | `4000` | Characters of page text handed to the model, 500 to 50000 |
| `timeout_secs` | `15` | Seconds one search or fetch may take, 1 to 60 |

Key values are read from the environment first, then from
`sintra.secrets.toml`; a provider whose keys are all unset is skipped.

### `[tools.weather]`

| Key | Default | Description |
|---|---|---|
| `default_location` | unset | Place used when a weather question names none and the asker's profile has no home city, such as `Moscow` or `Paris, France`, up to 100 characters; also "here" for `time.world` |

## `[voice]`

| Key | Default | Description |
|---|---|---|
| `listen` | `["wake", "addressed"]` | Active listening modes: `wake`, `addressed`, `open` |
| `names` | built-in spellings | Spellings of the assistant's name; when set, they replace синтра, сентра, sintra, cintra and centra. A one-word Russian name also answers to its colloquial calls (Вася: васян, вась, васек, васька; Алиса: алис) and knows its case forms (васю, васей), which name the assistant inside a phrase without calling it. Calls such as «эй», «алё», «слышь», "hey" may precede any name |
| `volume_ceiling` | `100` | Highest volume a command can set, at most 150 |
| `speech_loopback` | `false` | Use a stand-in that logs voice and answers with a tone instead of `sintra-speech` at `[speech] socket` or `tcp` ([voice.md](voice.md#speech-port)) |
| `restore` | `true` | Save each Discord voice room (channel, music queue and position, pause, volume) in `sintra.db` and bring it back after a restart or crash if people are still in the channel; `/leave` forgets it ([voice.md](voice.md#state-across-restarts)). Read at start |
| `restore_max_age_minutes` | `360` | Saved rooms older than this are not restored, 1 to 10080. Read at start |
| `follow_up_seconds` | `8` | After a reply, how long the conversation goes on without the name, 0 to 60; `0` turns follow-ups off ([voice.md](voice.md#conversation)). Read at start |
| `follow_up_scope` | `"speaker"` | Who may follow up without the name: `speaker` (the person answered) or `room` (anyone listed). Read at start |
| `chat_idle_minutes` | `3` | Quiet minutes after which chat mode ends, 1 to 60. Read at start |
| `barge_in_scope` | `"anyone"` | Whose voice over a reply stops it: `anyone` listed or only the person `answered`. Read at start |
| `barge_in_ms` | `300` | How long someone must be loud over a reply before one recognized word stops it (two words always do), 100 to 2000. Read at start |
| `expressive` | `true` | Teach the agent tags for mood, volume, pace and pauses in spoken replies, such as `[радостно]` or `[whisper]` ([voice.md](voice.md#expressive-speech)). Voice rooms always read the tags, so they are never spoken; text replies have them removed. Applies from the next turn |
| `expressive_sounds` | `true` | Also teach the sound tags (`[звук:бадум-тсс]`, `[sound:ding]`) and list up to 40 soundpad names in the prompt. Applies from the next turn |
| `soundpad_dir` | `$XDG_DATA_HOME/sintra/sounds`, else `~/.local/share/sintra/sounds` | The [soundpad](soundpad.md) folder; relative paths are beside the config. The old key `sounds_dir` is read as this one. Not editable from the dashboard. Read at start |
| `soundpad_max_seconds` | `10` | Longest a soundpad sound plays, 1 to 30; longer ones are cut with a fade. Not editable from the dashboard. Read at start |

## `[speech]`

Read by `sintra-speech` and by `sintra`, which starts the engine and connects
to it. See [speech.md](speech.md) and [voice.md](voice.md#running-on-a-raspberry-pi).

| Key | Default | Description |
|---|---|---|
| `socket` | `sintra-speech.sock` | Unix socket; relative paths are beside the config. Mode 0600 |
| `tcp` | unset | Extra TCP address such as `0.0.0.0:7410`, for a core on another machine. Unencrypted: LAN only. When set, `sintra` connects there and starts nothing |
| `models_dir` | `$XDG_DATA_HOME/sintra/models`, else `~/.local/share/sintra/models` | Model directory; relative paths are beside the config |
| `locales` | `["ru", "en"]` | Languages loaded at start; each adds one recognizer and one voice |
| `default_locale` | `ru` | Language of a stream whose speaker's language is unknown; must be in `locales` |
| `stt` | profile defaults | Streaming recognizer per language, e.g. `{ ru = "zipformer-ru-small", en = "zipformer-en-20m" }` |
| `second_pass` | `true` on `desktop` and `server`, else `false` | Decode each finished utterance again with `second_pass_stt` for the final transcript ([speech.md](speech.md#second-pass)). Set explicitly, a missing model stops the engine; unset, it is skipped with a warning |
| `second_pass_stt` | profile defaults | Second-pass recognizer per language, e.g. `{ ru = "gigaam-v3-ru", en = "parakeet-tdt-0.6b-v3" }` |
| `tts` | profile defaults | Default voice per language, e.g. `{ ru = "piper-ru-dmitri", en = "piper-en-ljspeech" }`. People and rooms can choose others ([voice.md](voice.md#choosing-a-voice)); the dashboard's Voices tab edits this key. A voice no longer in the catalog ([speech.md](speech.md#voices)) is replaced by the profile's default with a warning |
| `tts_rate` | `100` | Default speaking rate in percent (50-200); people can change their own |
| `tts_normalize` | `true` | Scale each voice by its catalog gain so all speak at about -20 dBFS |
| `tts_stress` | `true` | Restore ё and place word stress in Russian text with RUAccent (`ruaccent-tiny`, 28 MB, about 70 MB of RAM) before synthesis; Vosk voices read the stress, the others get ё. Without the models installed the engine starts and Russian text is still normalised ([speech.md](speech.md#russian-text-front-end)) |
| `tts_memory_mb` | from `profile`: 300 `pi4`, 600 `pi5`, 1500 `desktop`, 4000 `server` | RAM for loaded voices; the least recently used one is unloaded past it. A medium voice takes about 95 MB, a `high` one 150 MB, each Supertonic speaker is counted as 190 MB (they share one model); at least the voice being loaded stays |
| `stt_threads` | from `profile` | ONNX threads per recognition stream and per second-pass decode (1-16) |
| `tts_threads` | from `profile` | ONNX threads for synthesis (1-16) |
| `end_of_turn_ms` | `700` | Silence that ends a turn (100-3000); Discord voice sends this plus 700 ms of silence after each speaker's last packet |
| `name_boost` | `5` | How strongly recognition favors `[voice] names` (0-20, `0` off). Above about 6 ordinary words start to turn into the name. Second-pass models scale their own tuned boost by `name_boost / 5` |
| `spawn` | `true` | `sintra serve` and `sintra voice-test` start `sintra-speech` on `socket` and restart it with backoff (1 s up to 60 s). Ignored with `tcp`; nothing is started while another engine answers on the socket |
| `binary` | next to `sintra`, else `sintra-speech` on PATH | Engine executable for `spawn`; relative paths are beside the config |
| `capture_dir` | unset | Directory where `sintra-speech serve` saves the first two minutes of every voice stream as `<unix time>-stream<id>.wav` (16 kHz, as the engine heard it) for `sintra-speech diagnose` ([voice-troubleshooting.md](voice-troubleshooting.md#what-the-engine-heard)). It records everyone who speaks; set it only while chasing a problem. Relative paths are beside the config |
| `final_recognizer` | `local` | Final transcript of each utterance: `local`, or `nvidia` for NVIDIA's hosted Whisper large-v3, which **receives the audio of every finished utterance**. Partials stay local; errors and timeouts fall back to the local final. Needs `NVIDIA_API_KEY` ([speech.md](speech.md#cloud-final-transcripts), ADR 0009) |

### `[speech.nvidia]`

Used with `final_recognizer = "nvidia"`. The dashboard's Recognition tab edits
`final_recognizer`, `language` and `timeout_ms`; `endpoint` and `function_id`
decide where the key and the audio go, so they are edited in the file only.

| Key | Default | Description |
|---|---|---|
| `language` | `locale` | `locale` sends the stream's `ru` or `en`; `multi` lets Whisper detect the language |
| `timeout_ms` | `2500` | Wait at most this long (300-15000) before using the local final |
| `endpoint` | `https://grpc.nvcf.nvidia.com:443` | Riva gRPC endpoint; `http://host:50051` for a self-hosted Riva or Whisper NIM in the LAN |
| `function_id` | `b702f636-f60c-4a3d-a6f4-f3568c13bd7d` with the default endpoint, none otherwise | NVCF function id of the model, sent as the `function-id` header |

## `[music]`

| Key | Default | Description |
|---|---|---|
| `sources` | `["radio", "soundcloud", "youtube", "local"]` | Enabled sources; add `spotify` to enable it ([music.md](music.md)) |
| `ytdlp` | `"yt-dlp"` | Program for YouTube, SoundCloud and links: a name on `PATH` or a full path |
| `default_request` | unset | What a request naming nothing («включи музыку», "play something") plays when the room has no earlier request to repeat, such as `"lofi"`; unset, Sintra asks what to play |

## `[scheduler]`

Timers, alarms, reminders and scheduled agent tasks ([scheduler.md](scheduler.md)).
Read at start.

| Key | Default | Description |
|---|---|---|
| `enabled` | `true` | Run jobs and offer the scheduler tools; off, the tools refuse and stored jobs wait |
| `grace_seconds` | `300` | How late, 0 to 86400, a one-shot job missed while Sintra was down may still run; later ones are reported as missed |
| `max_jobs_per_person` | `50` | Active jobs one person may own, 1 to 1000 |
| `timezone` | system zone | IANA zone (`Europe/Moscow`) for people without `timezone` in `acl.toml` |

## `[watch]`

Watches the agent sets on web pages to react when they change
([watch.md](watch.md)). Read at start; the dashboard does not edit it.

| Key | Default | Description |
|---|---|---|
| `enabled` | `true` | Accept and check watches; off, `watch.create` refuses and stored watches wait |
| `min_interval_seconds` | `10` | Shortest time between two checks, 2 to 3600; shorter requests are raised to it |
| `default_interval_seconds` | `30` | Interval when the request names none, from `min_interval_seconds` to 86400 |
| `max_active` | `5` | Active watches one person may have, 1 to 100 |
| `default_ttl_minutes` | `120` | Lifetime when the request names none, 1 to `max_ttl_minutes` |
| `max_ttl_minutes` | `720` | Longest lifetime, 1 to 10080; longer requests are cut to it |
| `max_failures` | `5` | Failed checks in a row that stop a watch, 1 to 100 |
## `[browser]`

The built-in browser ([browser.md](browser.md)). Read at start; the dashboard
edits only `engine`, which applies at the next start, and keeps the rest.

| Key | Default | Description |
|---|---|---|
| `enabled` | `false` | Offer the `browser.*` tools, tab watches and the dashboard's Browser page |
| `engine` | `chrome` | `chrome` (Chrome or Chromium over the DevTools protocol) or `firefox` (Firefox over WebDriver BiDi, needs geckodriver on `PATH`) |
| `executable` | unset | The browser to launch: Chrome or Chromium, found on `PATH` (`chromium`, `google-chrome`, …) and in the usual install paths when unset; Firefox, found on `PATH` as `firefox-esr` or `firefox` |
| `cdp_url` | unset | DevTools address of a running Chrome (`http://127.0.0.1:9222` or `ws://…`); Sintra attaches instead of launching and leaves it running. Only with `engine = "chrome"` |
| `headless` | `true` | Run without a window; `false` needs a display |
| `display` | unset | X display for a headed browser, such as `:99` from Xvfb |
| `sandbox` | `true` | The browser's sandbox; set `false` only when Sintra runs as root (Chrome refuses its sandbox then) or Firefox's content sandbox cannot start, as in some containers |
| `profile_dir` | `browser-profile` beside `sintra.toml`, `browser-profile-firefox` for Firefox | Cookies, sign-ins and site data; a relative path is taken from the configuration's directory; created with mode 0700 |
| `max_tabs` | `4` | Open tabs at once, across all conversations, 1 to 20 |
| `idle_close_minutes` | `30` | A tab unused this long is closed, 1 to 1440; the browser quits once none is left |
| `allowed_hosts` | `[]` | Hosts opened even though private or local, such as `127.0.0.1` or `game.lan`; a name covers its subdomains |
| `blocked_hosts` | `[]` | Hosts never opened, with their subdomains; wins over `allowed_hosts` |
| `allow_eval` | `false` | Offer `browser.eval`, which runs the model's JavaScript in a page |
| `snapshot_max_chars` | `6000` | Longest page snapshot or `browser.inspect` report the model gets, 1000 to 50000 |

## `[lichess]`

Chess on Lichess through the official Bot API ([lichess.md](lichess.md)).
Read at start; the dashboard shows whether it is on and stores
`LICHESS_TOKEN` (Settings → Automation → Lichess), and keeps the section on
save.

| Key | Default | Description |
|---|---|---|
| `enabled` | `false` | Offer the `lichess.*` tools and follow the account's challenges and games |
| `base_url` | `https://lichess.org` | The Lichess server; another address only for tests |
| `reply_to` | `last` | Where challenges, the opponent's moves and Sintra's replies are announced: `last`, the conversation where a `lichess.*` tool was last used (the owner's DMs until one is, and again after a restart), or `dm`, the owner's DMs |
| `players` | `{}` | Known players: Lichess username = `acl.toml` person id. Their challenges are announced; others are left to expire |
| `auto_accept` | `false` | Accept challenges from `players` without asking |

## `[recording]`

Voice-room recordings ([recording.md](recording.md)). Read at start; the
dashboard does not edit it, and saving the general configuration from the
dashboard keeps it.

| Key | Default | Description |
|---|---|---|
| `enabled` | `true` | Allow recordings: the commands, tools and the dashboard's Recordings page |
| `dir` | unset | Recordings folder, relative to `sintra.toml`; unset: `$XDG_DATA_HOME/sintra/recordings` or `~/.local/share/sintra/recordings` |
| `max_minutes` | `120` | A recording stops by itself after this long, 1 to 720 |
| `keep_days` | `30` | Finished recordings older than this are deleted, 0 to 3650; 0 keeps them |
| `max_total_mb` | `2048` | Folder size cap, 16 to 1048576; the oldest finished recordings go first, and a running one stops when it alone is over |
| `anyone_can_stop` | `true` | Anyone in the room may stop a recording, whatever `acl.toml` grants for `recording.stop` |
| `nickname_indicator` | `true` | Put 🔴 before Sintra's nickname in the guild while it records |

Who may start, list and play recordings is `recording.*` in `acl.toml`; the
example grants it to the owner only.

## `[metrics]`

Load and latency measured in memory for the Monitoring page
([metrics.md](metrics.md)). Read at start.

| Key | Default | Description |
|---|---|---|
| `enabled` | `true` | Sample load each second and record latencies; `false` turns the sampler, the store and the endpoints off |
| `retention_hours` | `24` | Hours of minute buckets kept in memory, 1 to 24; the last 15 minutes are always kept per second |
| `prometheus` | `false` | Serve `GET /metrics` in the Prometheus text format, behind the gateway token |

Nothing is written to disk; series start empty at each start. No message
text is recorded.

## `[mcp]`

MCP servers whose tools the agent uses: transports, keys, discovery and the
CLI are in [mcp.md](mcp.md).

| Key | Default | Description |
|---|---|---|
| `promote_turns` | `3` | Turns a tool found by `tools.search` stays offered, 1 to 50 |
| `search_results` | `5` | Most results of one `tools.search`, 1 to 20 |
| `servers` | `[]` | `[[mcp.servers]]` entries ([mcp.md](mcp.md#configuration)) |

Servers are applied within five seconds of a change saved by the dashboard;
`sintra mcp` edits reach a running `sintra serve` after a restart. Saving the
general configuration from the dashboard keeps `[mcp]` from the file.

Skills are not configured here: they are directories in `skills/` beside
`sintra.toml` and in the user data directory ([skills.md](skills.md)).

## `[channels]`

Chat platforms `sintra serve` connects to. Each is off by default.

```toml
[channels.telegram]
enabled = true

[channels.discord]
enabled = false
```

| Key | Default | Description |
|---|---|---|
| `enabled` | `false` | Connect when the bot token is set |

`[channels.discord]` also takes the voice settings, read at start:

| Key | Default | Description |
|---|---|---|
| `voice` | `true` | Join voice channels, listen and play music ([channels.md](channels.md#voice)) |
| `voice_auto_join` | `false` | Follow people with the `owner` role in `acl.toml` into the voice channel they join |
| `voice_idle_minutes` | `5` | Minutes alone in a voice channel before leaving it, at least 1 |

The dashboard does not edit `voice.speech_loopback`, `music.ytdlp`,
`music.default_request` or these
voice keys; saving from it keeps their values from the file.

The bot token is a secret with a fixed name, `TELEGRAM_BOT_TOKEN` or
`DISCORD_BOT_TOKEN`, read from the environment first and then from
`sintra.secrets.toml` (the dashboard can store it). No provider may use these
names as `api_key_env`, because a provider's key is sent to a URL anyone with
the dashboard token can choose.

Every five seconds `sintra serve` compares the running adapters with the
configuration: it starts a channel that is enabled and has a token, stops one
that was disabled or lost its token, and restarts one whose token or
`voice.names` changed. A channel that failed to start is retried after 30
seconds. The state of each channel is in `GET /api/v1/status`
([api.md](api.md#status)).

Who may talk to Sintra in a channel is set in [`acl.toml`](#acltoml); without
it every channel message is ignored. Setting up each platform, and how groups
are handled: [channels.md](channels.md).

## `sintra chat`

Sends one message to the agent as the owner and prints the reply; tool steps
go to stderr. Takes `--config`, `--secrets`, `--acl` and `--db` like `sintra
serve`. With `--session <name>` the conversation is kept in the database under
`cli:<name>`, and the next call with the same name continues it; without it
nothing is stored.

```bash
sintra chat --config sintra.toml --session home "Который час в Токио?"
sintra chat --config sintra.toml --session home "А в Лондоне?"
```

## `sintra serve`

| Flag | Default | Description |
|---|---|---|
| `--config`, `-c` | `sintra.toml` (`SINTRA_CONFIG`) | Configuration file |
| `--listen` | `127.0.0.1:7400` | Address and port of the HTTP server |
| `--web-dir` | unset | Directory with the built dashboard; without it only the API is served |
| `--secrets` | `sintra.secrets.toml` beside the config (`SINTRA_SECRETS`) | Where keys and bot tokens entered in the dashboard are stored |
| `--acl` | `acl.toml` beside the config (`SINTRA_ACL`) | People and access rules; a missing file means owner only |
| `--db` | `sintra.db` beside the config (`SINTRA_DB`) | SQLite chat history of the dashboard and the channels |

Generate a token with `openssl rand -hex 32`. The command refuses to start when
`SINTRA_GATEWAY_TOKEN` is unset or shorter than 32 characters.

Unknown keys, empty provider fields and repeated provider names, listening
modes or sources are rejected.

## Chat history

`sintra serve` keeps conversations in the SQLite file from `--db`: the
dashboard chat under `dashboard:<session>`, channel conversations under
`<channel>:<chat id>` (`telegram:<chat id>/<topic id>` for a Telegram forum
topic), and `sintra chat --session` under `cli:<name>`. Each
conversation keeps its last `agent.history_messages` messages (40 by default), older ones folded into a summary note. The database keeps the 500 most
recently used conversations of each namespace (`dashboard`, `cli` and each
channel), so channel chats never push out the dashboard's or the terminal's. A row that cannot be read is dropped with a warning. The
file holds message text and tool results, so on Unix Sintra creates it and its
`-wal` and `-shm` files with mode 0600 and narrows an existing file to 0600
at start, like the secrets file.

## `acl.toml`

People, the guest fallback and ordered access rules. Start from
[configs/acl.example.toml](../configs/acl.example.toml). The file is read at
start; restart after editing it.

Without the file only the owner uses tools: the dashboard user (signed in with
the gateway token) and `sintra chat`, both with the role `owner`. No channel
account is known, so channel messages are ignored and logged at `info` as
`account=<channel>:<id>`; copy that into `accounts` to let the person in.

```toml
[[people]]
id = "alex"                       # stable id across channels
name = "Лёша"                     # name in shared voice rooms; optional
roles = ["owner"]
locale = "ru"                     # ru or en; default: the language of each message
timezone = "Europe/Moscow"        # IANA zone for reminders and alarms; optional
accounts = ["telegram:123456789", "discord:987654321098765432"]

[guests]                          # optional; without it unknown senders are ignored
roles = ["guest"]
```

| Key | Description |
|---|---|
| `people[].id` | Non-empty, unique, must not start with `guest:` |
| `people[].name` | How voice turns label the person (`[Лёша] …`) whatever their Discord nickname; optional, default the display name ([voice.md](voice.md#several-people-in-a-room)) |
| `people[].roles` | Roles the rules refer to |
| `people[].locale` | Reply language for notices; optional |
| `people[].timezone` | IANA zone for the person's alarms, reminders and cron jobs; optional, an unknown name falls back to `[scheduler] timezone` with a warning |
| `people[].accounts` | `<channel>:<user id>`, both parts non-empty; an account may belong to one person only |
| `guests.roles` | Roles of senders no person lists; their principal id is `guest:<channel>:<user id>` |

Channel senders have `account` assurance. The audience of a reply is 1 in a
direct chat and the member count in a group when the platform reports it. A
group of unknown size counts as unlimited, so any `max_audience` rule denies
there rather than guess, and `max_audience = 1` keeps private data out of
groups.

Channel turns have fixed limits, so no sender can run up the LLM bill. The
owner is never rate-limited; other people may start 10 turns at once and then
one every 6 seconds, guests 3 at once and then one every 20 seconds. Messages
over the limit are dropped and logged with the principal id. In each
conversation one turn runs and at most 3 wait, in arrival order; further
messages are dropped and the sender is told once that Sintra is busy. At most
4 channel turns run at once; sending the reply does not count, and a reply not
delivered within 60 seconds is given up.

Rules are ordered. The first rule whose roles and capability globs match
decides; no match means deny.

```toml
[[rules]]
roles = ["owner"]
allow = ["*"]

[[rules]]
roles = ["member"]
allow = ["music.*", "voice.*", "timer.*"]

[[rules]]
roles = ["member"]
allow = ["mcp.*"]
min_assurance = "account"   # room | voiceprint | account
confirm = "inline"          # none | inline | owner
max_audience = 1            # deny when more people would hear the answer
```

A call from an identity weaker than `min_assurance` asks the owner to confirm in
a direct message.

Music and voice capabilities are `music.play`, `music.pause`,
`music.resume`, `music.stop`, `music.skip`, `music.volume`, `music.queue`
(also "what's playing"), `voice.join` and `voice.leave`. They cover the LLM
tools of the same names, the Discord voice commands and spoken fast-path
commands alike; a spoken or typed command runs only on a plain allow, since
there is nobody to confirm it.

Scheduler capabilities are the tool names `timer.set`, `timer.list`,
`timer.cancel`, `alarm.set`, `alarm.list`, `alarm.cancel`, `reminder.set`,
`reminder.list`, `reminder.cancel`, `schedule.task` and `message.send`; typed
and spoken timer phrases use the `timer.*` ones. `remind.others` lets a person
schedule reminders and tasks for someone else, and `message.others` lets
`message.send` write to another person or chat ([scheduler.md](scheduler.md#permissions)).

Watch capabilities are `watch.create`, `watch.list` and `watch.cancel`;
`http.request` calls an API with any method and body. None of them is
covered by `web.*`, so the example policy leaves them to the owner
([watch.md](watch.md#tools)).

Besides tool capabilities, the rules grant `command.model`: switching a
conversation's provider with `/model <name>` ([channels.md](channels.md#commands)).
Only an allowing rule without `confirm` lets it through; the owner's `*`
covers it. The other commands need no capability.

Unknown keys, repeated person ids, malformed accounts and an account listed
twice are rejected, and Sintra does not start.
