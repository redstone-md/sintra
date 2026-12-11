# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Lichess through the official Bot API ([docs/lichess.md](docs/lichess.md)):
  a new `sintra-lichess` crate and `[lichess]` section, `LICHESS_TOKEN`
  stored from the dashboard (Settings → Automation → Lichess) or the
  environment, and the `lichess.*` tools to accept, decline and send
  challenges, list games, read a game as FEN and SAN moves with whose turn
  it is, move in SAN or UCI (checked with `shakmaty`), resign, handle draws,
  chat and, for the owner with a confirmation, upgrade the account to BOT.
  A normal account is refused with the upgrade explained. The account's
  event stream announces known players' challenges (`auto_accept` accepts
  them), and each game's stream gives Sintra a turn on her move, announced
  in the conversation where Lichess was last used, spoken in voice rooms.
  Requests go one at a time and wait out `429` answers.
- `browser.drag` and `browser.inspect`, and `fx`,`fy` fractions of an
  element's box for `browser.click`
  ([docs/browser.md](docs/browser.md#boards-and-canvas-apps)): boards whose
  squares are not elements, such as lichess's chessground, are read as
  element boxes and played with trusted pointer down, moves and up (CDP on
  Chrome, WebDriver BiDi on Firefox). Snapshots mark layers of positioned
  items, such as a board of pieces, for `browser.inspect`.
- Russian text front-end in `sintra-speech`
  ([docs/speech.md](docs/speech.md#russian-text-front-end)): numbers,
  ordinals, dates, times, years, money, units, percent, abbreviations
  («т.е.», «ул.»), acronyms («МГУ» as «эм-гэ-у») and Latin brand names
  («YouTube» as «ютуб») are written as Russian words in the case the
  sentence needs before synthesis. Round-trip WER of the eight test
  sentences fell from 11.8-18.8% to 0-3.5% on every Russian voice.
- ё restoration and word stress from RUAccent (MIT) in its tiny mode,
  ported to Rust on its ONNX models and dictionaries (`ruaccent-tiny`,
  28 MB, `speech.tts_stress`, default on): 44 of 47 tricky words stressed
  right against 37 for espeak-ng, 3-8 ms per sentence (ADR 0013).
- Five Russian Vosk TTS voices (`vosk-ru-f1` … `-f3`, `vosk-ru-m1`, `-m2`,
  Apache-2.0, one 135 MB download): UTMOS 3.0-3.3 against 2.2-2.6 for the
  commercial-use Piper voices, the stress marks of the front-end are read,
  and questions end with a rising pitch.
- `sintra-speech text` prints how each line of a text will be given to a
  voice, with `--stress` for the marks Vosk voices get.
- Markdown, emoji and links are no longer read aloud: every voice gets list
  items as sentences, link text without its address and bare links as
  their host name.
- Voice-room recording ([docs/recording.md](docs/recording.md)): a new
  `sintra-recording` crate writes one Ogg Opus layer per speaker (labelled
  with the display name and `acl.toml` person), Sintra's speech, music and
  effects on one 48 kHz timeline, plus a mix, waveform peaks and a JSON
  manifest with turn and interruption markers. Audio is encoded as it
  arrives with bounded memory; a crash leaves playable files that the next
  start closes as `interrupted`. `[recording]` sets the folder,
  `max_minutes`, `keep_days`, `max_total_mb`, `anyone_can_stop` and the 🔴
  nickname indicator.
- Recording consent: a start is spoken in the room (RU/EN by the room's
  language) and posted in the channel's chat, people who join are told, and
  anyone in the room may stop it. Start and stop by voice («Синтра, начни
  запись», «стоп запись»), `/record start|stop|list|play`, the tools
  `recording.start`, `recording.stop`, `recording.list`, `recording.play`
  (capability `recording.*`, owner only in the example `acl.toml`) and the
  dashboard.
- Recordings play back into a voice room as queued tracks decoded by
  ffmpeg, and through `/api/v1/recordings` (list, manifest, delete, audio
  with range requests, peaks, start, stop and play in a room).
- Dashboard **Recordings** page: the rooms Sintra is in with start and stop,
  every recording with participants, length and size, a multitrack player
  with waveform, mute, solo and volume per layer, downloads and deletion.
- Metrics and monitoring ([docs/metrics.md](docs/metrics.md)): a new
  `sintra-metrics` crate keeps load and latency in bounded in-memory rings:
  CPU and memory of the machine and of each process group (Sintra, the
  speech engine, Chrome, ffmpeg, yt-dlp, MCP servers), p50/p90/p99 of each
  turn stage (end of turn, recognition, queue, context, LLM, tools,
  synthesis), the voice delay to the first reply audio and its critical
  path, LLM first token, total time, tokens per second, errors and
  fallbacks per provider and model, tool and music search times, and the
  speech engine's recognition and synthesis timings. No message text is
  recorded. `[metrics]` enabled, retention_hours and prometheus.
- `/api/v1/metrics/series`, `/summary`, `/live` and `/stream` (server-sent
  events: a live snapshot, typed activity events and a tick each second);
  optional Prometheus `GET /metrics` behind the gateway token.
- Dashboard **Monitoring** page (System): turns, voice rooms, top consumers
  and live events now; CPU and memory by process; latency percentiles,
  providers, tools, where the wait goes, speech engine busy time, errors and
  fallbacks; waterfalls of recent turns. Overview gets CPU and voice delay
  sparkline tiles.
- Dashboard **Users** page and `/api/v1/users` ([docs/users.md](docs/users.md)):
  add, edit and remove people of `acl.toml` with display names, roles, linked
  accounts, language and time zone; see which tools each role gets and edit
  the ordered rules; turn guests on or off. Saves keep the file's comments,
  leave `acl.toml.bak`, refuse to remove the last owner and apply without a
  restart. Accounts that wrote but are not listed are shown (never the message
  text) with Add as person and Link to….
- Skill editor on the Skills page and `/api/v1/skills` create, update and
  copy ([docs/skills.md](docs/skills.md#writing-and-editing-skills-on-the-dashboard)):
  write workspace skills with a Markdown preview, duplicate, delete, and copy
  builtin or installed skills to the workspace to change them.
  `enabled: false` in the frontmatter switches a skill off.
- Confirmation dialogs before deleting skills, people and MCP servers.
- `people[].name` in `acl.toml`: the name voice turns use for a person in
  shared rooms.
- Soundpad ([docs/soundpad.md](docs/soundpad.md)): Sintra's own folder of
  meme sounds with an index of names, Russian and English aliases, tags,
  source, licence and loudness (`soundpad.toml`). Sounds are decoded by
  ffmpeg, brought to one loudness under speech and cut at
  `[voice] soundpad_max_seconds`. `[звук:NAME]` in a reply, the tools
  `sound.play`, `sound.list`, `sound.search`, `sound.fetch`, Discord
  `/sound <name>` and `/sounds`, and the voice phrase «Синтра, звук
  бадум-тсс» play them; names match across languages, transliteration and
  typos. New crate `sintra-soundpad`.
- Sounds from the internet: MyInstants search and pages, Freesound API v2
  with `FREESOUND_API_KEY` (CC licence and author stored), direct audio
  links and video clips through yt-dlp, all through `web.fetch`'s guarded
  client with size and time limits. `sintra sounds list|search|fetch|seed`;
  `seed` downloads a 14-sound starter pack on request, none ship with Sintra.
- `/api/v1/sounds` endpoints to list, search, fetch, seed, upload, rename
  and remove soundpad sounds and to read their audio.
- Dashboard **Soundpad** page (Extensions): sounds with previews, rename,
  aliases, tags and removal, internet search with previews, links, file
  uploads and the starter pack.
- Built-in browser ([docs/browser.md](docs/browser.md), ADR 0011): a new
  `sintra-browser` crate drives a real Chrome or Chromium over the DevTools
  protocol (`chromiumoxide`) with a persistent profile, headless, headed under
  Xvfb or attached through `cdp_url`. Tools `browser.open`, `browser.snapshot`,
  `browser.click`, `browser.type`, `browser.press`, `browser.scroll`,
  `browser.wait`, `browser.tabs`, `browser.close` and, with `allow_eval`,
  `browser.eval`; pages are read as compact text with numbered elements, and
  each conversation owns its tabs. Every document request passes the
  public-address guard unless `allowed_hosts` names the host. No stealth or
  CAPTCHA solving: human checks are passed by the owner in the live view.
- `[browser]` (`enabled`, `executable`, `cdp_url`, `headless`, `display`,
  `sandbox`, `profile_dir`, `max_tabs`, `idle_close_minutes`, `allowed_hosts`,
  `blocked_hosts`, `allow_eval`, `snapshot_max_chars`).
- `watch.create` takes `tab`: a watch reads an open browser tab, so the agent
  reacts to the other players' moves in a browser game.
- Firefox as a second browser engine (ADR 0012): `[browser] engine =
  "firefox"` drives a real Firefox with its own persistent profile
  (`browser-profile-firefox`) over WebDriver BiDi through geckodriver
  (`thirtyfour`). Tools, snapshots, the navigation guard, popups, tab
  watches, the live view, idle close and `max_tabs` work as on Chrome;
  `cdp_url` stays Chrome-only. A missing Firefox or geckodriver is reported
  with install hints for Debian 13. No stealth on Firefox either.
- `[browser] engine` (`chrome` by default) and an engine selector in the
  dashboard's Settings → Automation; `/api/v1/browser` and `/api/v1/config`
  report the engine.
- `/api/v1/browser` (tabs, open, close, screenshot, input) and a Browser page
  on the dashboard with a live view for passing checks and signing in.
- Watches ([docs/watch.md](docs/watch.md)): the agent sets hooks on itself
  with `watch.create`, `watch.list` and `watch.cancel`. A watch polls a public
  address (JSON pointer, CSS selector, regex or the whole text, optional
  headers) and, on a change, runs a turn as its creator in the conversation
  where it was asked, spoken in a voice room after the current speech. Watches
  expire (2 h by default), stop after repeated failed checks and survive
  restarts in `sintra.db`.
- `http.request`: one call to a public API with any method, headers and a
  body, behind the `web.fetch` address guard; owner-only unless `acl.toml`
  names it. Together with a watch it lets Sintra play an online chess game.
- `[watch]` (`enabled`, `min_interval_seconds`, `default_interval_seconds`,
  `max_active`, `default_ttl_minutes`, `max_ttl_minutes`, `max_failures`).
- `GET /api/v1/watches`, `DELETE /api/v1/watches/{id}` and a Watches section
  on the dashboard's Schedule page.
- Active skills ([docs/skills.md](docs/skills.md#active-skills)): a skill the
  agent loads with `skills.read` stays on in that conversation, survives
  restarts in `sintra.db` and is added to every turn's system prompt, up to
  `agent.active_skills_chars`, until `skills.deactivate`, `/clear` or the
  dashboard's Skills page switches it off.
- `GET /api/v1/skills/active` and `POST /api/v1/skills/active/deactivate`.
- The history budget is sized from the answering model's context window, from
  the provider's new `context_window` or models.dev:
  `agent.context_budget` (`"auto"` or tokens), `agent.context_percent` and
  `agent.default_context_window`, editable on the dashboard.
- Background summaries: after a turn, a history past
  `agent.soft_compact_percent` of the budget or of `history_messages` is
  summarized on a separate task and swapped in by the next turn, which never
  waits for it.
- `sintra-speech diagnose <wav or directory>` shows what each stage heard:
  input levels with hints (quiet, clipped, noisy), the turns the VAD cut, and
  the streaming and second-pass text of each; `--json` for scripts
  ([docs/voice-troubleshooting.md](docs/voice-troubleshooting.md#what-the-engine-heard)).
- `[speech] capture_dir` records the first two minutes of every voice stream
  the engine receives, for replaying with `diagnose`; off by default.
- Voices `piper-en-hfc-female` and `piper-en-hfc-male` (Hi-Fi-CAPTAIN,
  non-commercial dataset), the best-scored Piper English voices.
- A pause after a word that cannot end a request ("и", "чтобы", "and",
  "the") holds the turn open 500 ms longer.

### Changed
- The `desktop` profile's Russian voice is now `vosk-ru-m1` instead of
  `piper-ru-denis`.
- Spoken replies are asked for short sentences with full punctuation and
  written-out abbreviations, which the voices read with better phrasing.
- Speech protocol version 3: the core asks the engine for its timings
  every two seconds (`Stats`). `sintra` and `sintra-speech` must be
  upgraded together.
- Expressive speech sounds natural: moods change only pace (±8% at most)
  and loudness, no longer pitch. Pitch was shifted by replaying the audio
  faster or slower, which moved the formants (a chipmunk or robot voice);
  `[шёпотом]` replaced the voice with filtered noise and is now the same
  voice, quieter and slower. A 150 ms breath separates a change of voice.
- The synthesized laugh, sigh, fanfare and drumroll are gone; those names
  now come from the soundpad. Six synthesized tones stay.
- `[voice] sounds_dir` is now `soundpad_dir` (the old key still works) and
  defaults to `~/.local/share/sintra/sounds`; its files are matched by the
  soundpad index instead of by English effect name.
- Dashboard settings are grouped into eight categories (Assistant, Models,
  Voice, Speech engine, Media, Automation, Channels, System) shown as tabs,
  each a masonry grid of small cards; every field kept its place in the
  draft and the save bar. A category has its own link,
  `#/settings/<category>`. New cards list every key and token with its
  status, explain where access is set (`acl.toml`), link the pages that
  manage the rest, and switch the theme and language.
- The Overview is a bento grid: the gateway as the hero tile, the LLM chain,
  providers, speech (voices, rate, final transcripts), channels, MCP,
  soundpad, browser, coming-up jobs, listening and active watches. The
  Schedule, Browser, Memory, MCP, Skills, Soundpad and Phrase playground
  pages use the same bento and masonry grids.
- The dashboard is redesigned around an ops-console layout: the amber-minimal
  theme with Inter, JetBrains Mono and Source Serif 4; an inset sidebar with
  five groups (Assistant, Voice and media, Integrations, Operations), live
  count badges with a warning dot for a failing channel or MCP server, an
  instance menu (version, profile, uptime), the settings categories as a
  submenu, and search and docs links. Every page has an icon header with a
  strip of counters; Memory, Schedule, Skills, Soundpad, Users, Browser,
  Chat and the Phrase playground pair a list or table with a side rail of
  tools; settings categories sit in a vertical rail; empty and error states
  are framed with a Retry. New pages and parts: **Channels** (Telegram and
  Discord tiles with live state and their setup cards), Overview quick
  actions, a chat session rail and suggestion chips, a playground history,
  a storage gauge on Recordings, a skill tier filter and a sound search.
- The dashboard animates: pages fade in, tiles and cards reveal in a short
  stagger, cards that grow push their neighbours smoothly, counters count
  up, live states pulse and the save bar slides in. Everything follows the
  system's reduced-motion setting.
- `profile` defaults to `auto` instead of `pi4`, so a desktop or server
  without a `profile` line gets its larger models and the second pass.
- `[speech] end_of_turn_ms` defaults to 700 instead of 500: at 500 a pause
  inside a read sentence split one in three into two requests.
- Default voices: `supertonic-ru-f3` and `supertonic-en-f1` on `server`,
  `piper-ru-denis` and `piper-en-kristin` elsewhere (were
  `supertonic-ru-m1`, `piper-ru-dmitri` and `piper-en-ljspeech`), chosen by
  a listening audit ([docs/speech.md](docs/speech.md#voices)).
- Removed voices `piper-en-amy-low`, `piper-en-norman`,
  `piper-en-ljspeech-high` and `piper-en-gb-cori-high`, the weakest in the
  audit. A configured removed voice falls back to the default with a warning.

### Fixed
- «поставь себе вотчер хз, я походил» started a music search: the fast
  path read anything after «поставь» as a title. A pronoun after the verb,
  a personal pronoun or conjunction in the query, and objects such as
  «вотчер», «будильник» or «лайк» now send the phrase to the agent
  ([docs/music.md](docs/music.md)).
- Fast commands left no trace in the history, so the model denied music
  Sintra had started. The phrase and Sintra's answer, marked
  `[quick command]`, now join the conversation before its next turn.
- Tool calls a model writes as DSML with doubled bars or a short
  `<｜DSML｜calls>` opener are run instead of being posted as text.
- Replies were cut into clauses, and Supertonic sentences split, after
  abbreviations and initials («ул. Ленина», «т. е.», «А. С. Пушкин»), which
  dropped the voice's pitch and paused mid-phrase.
- The log no longer fills with `WS Invalid message` warnings from the
  browser driver: newer Chrome sends DevTools events chromiumoxide does not
  know, which it skips anyway.
- Voice rooms with several people: phrases said to Sintra while it is busy
  are answered with the next turn instead of being dropped as busy or rate
  limited, each line under its speaker's name; a reply cut off by someone
  else stays in the history as far as it was heard (or as unanswered), next
  to the interrupter's words; with three or more people, side talk no longer
  stops a reply, only the name or a stop word does
  ([docs/voice.md](docs/voice.md#several-people-in-a-room)).
- Voice attribution: speakers are labelled with `people[].name` from
  `acl.toml` or their Discord display name, with a short id when two share
  a name, and the model is told who is in the room and who speaks now.
  Audio is attributed only through a fresh SSRC announcement (held up to
  2 s, never guessed after a voice server change), and late transcripts of
  a replaced or closed stream stay with their speaker.
- Voice: a custom name answered only verbatim, so «алё, васян» was ignored
  with «вася» in `[voice] names`. Russian names now answer to their
  colloquial calls (васян, вась, васек, васька; алис for Алиса) and know
  their case forms, and «алё», «алло», «слышь», «йо» and "yo" count as calls
  before the name.
- Model archives whose entries start with `./` (Parakeet 110M) unpack.
- Voice: an expressive reply (a mood tag that shifts pitch) no longer
  crashes `sintra`. Clips at odd sample rates overflowed songbird's
  resampler buffer and aborted the process; speech is now resampled to
  48 kHz before it reaches songbird, and whole-buffer resampling no longer
  cuts the end of clips at odd rate ratios.
- A persona or mode switched on with a skill was forgotten after a few
  replies: its instructions lived only in a tool result, which history
  trimming and summaries dropped. Summaries now keep standing requests,
  facts about people and games in progress, in the conversation's language,
  and voice rooms summarize instead of silently dropping old messages.
- Tool calls that a provider returns as text (DeepSeek V3.2 DSML, DeepSeek V3
  and Kimi special tokens, Hermes/Qwen `<tool_call>`) are run as tool calls
  instead of being shown or spoken; streamed text is held back while it may
  be markup. Unreadable markup is dropped and the model is asked once more
  with a note that is never stored, so it no longer talks about a "DSML
  error". A provider error naming DSML or a failed tool-call parse moves the
  chain to the next provider. Replies and spoken clauses pass a last filter
  for leftover special tokens
  ([docs/agent.md](docs/agent.md#tool-calls-returned-as-text)).
- Volume: a number is always percent («громкость 3» is 3 %, no longer read
  on a 0-10 scale as 30 %); «тише» at a low level moves by at most half the
  level and never reaches 0 % (only mute does); a level above
  `[voice] volume_ceiling` is answered with the limit instead of a silent cut.
- Dashboard ([docs/ux-audit.md](docs/ux-audit.md)): forgetting a fact,
  cancelling a job or a watch, removing a sound and removing a stored key or
  bot token ask first; the chat suggestions follow the dashboard language;
  the soundpad file picker is translated and shows the chosen name; the
  overview tile subtitles wrap to two lines with the full text on hover;
  page header actions stay on the title row on phones.
- Speech recognition on real voice input (Discord-simulated speech, server
  profile): word error rate 13.8% to 10.4% overall, quiet speakers 33% to 4%
  ([docs/speech.md](docs/speech.md#recognition-quality)). Quiet input is
  lifted by a gain control before the VAD; the end of one turn no longer
  repeats at the start of the next; the second pass gets padding around the
  audio, without which Parakeet returned nothing for speech starting at
  once, and keeps the streaming text when it still returns nothing.
- Supertonic voices sound finished: 8 flow steps instead of 4 (UTMOS
  3.1-3.8 instead of 1.8-2.7 in Russian, pauses between sentences 0.6 s at
  most instead of 1.2 s), and every voice's leading and trailing silence is
  trimmed and its peaks soft-limited below full scale.

### Added
- `profile = "server"` for many-core machines with 16 GB or more: 16 parallel
  decodes, 2 STT and 4 TTS threads, 4000 MB for voices, the larger streaming
  English zipformer, a second pass with GigaAM v3 and Parakeet TDT 0.6B v3,
  and Supertonic voices ([docs/speech.md](docs/speech.md#profiles)).
- `profile = "auto"`: picks `pi4`, `pi5`, `desktop` or `server` from the
  Raspberry Pi board name, hardware threads and `/proc/meminfo`, logged at INFO.
- Second-pass recognition (ADR 0010): with `[speech] second_pass` (default on
  for `desktop` and `server`) each finished utterance is decoded again by an
  offline NeMo transducer, biased toward the assistant's name, and that text
  is the final transcript; the streaming text is the fallback. On synthesized
  commands Russian WER fell from 16.5% to 1.5% and the name was heard in 29
  of 32 instead of 23; English WER from 41.5% to 5.3% and the name in 59 of
  64 instead of none. `[speech] second_pass_stt` names the models per language.
- Catalog: `zipformer-en-large`, `gigaam-v3-ru`, `parakeet-tdt-110m-en`,
  `parakeet-tdt-0.6b-v3`, twenty Supertonic 3 voices (ten speakers, Russian
  and English, 44.1 kHz, OpenRAIL-M) and five Piper `high` English voices;
  the dashboard lists them in the Voices tab with the new `high` quality.
- `sintra-speech models download` without names fetches the configured
  profile's models, second pass included, once per shared archive.
- Dashboard: `server` and `auto` in the hardware profile select (en, ru).
- Shared context across conversations ([docs/memory.md](docs/memory.md#shared-context-across-conversations)):
  each turn also sees the speaker's latest messages from their other
  conversations, so a Discord voice room, Telegram and Discord chats and the
  dashboard know what was just said in the others. Finished turns, voice
  ones included, are logged per person in the new `recent_messages` table of
  `sintra.db` for a week; secrets are never logged; `/clear` forgets a
  conversation's messages. New `[memory]` keys `shared_context`,
  `shared_context_messages`, `shared_context_hours`, `shared_context_chars`
  and `shared_context_in_groups` (in group chats and shared voice rooms only
  the owner's context by default), also on the dashboard's Persona tab.
- Opt-in cloud final transcripts from NVIDIA's free hosted Whisper large-v3
  (build.nvidia.com): `[speech] final_recognizer = "nvidia"` and
  `[speech.nvidia]` (`language`, `timeout_ms`, `endpoint`, `function_id`), key
  `NVIDIA_API_KEY` from the environment or `sintra.secrets.toml`. Only the
  final of each finished utterance goes to the cloud; partials stay local, and
  errors, timeouts, rate limits and invented subtitle credits fall back to the
  local final behind a breaker ([docs/speech.md](docs/speech.md#cloud-final-transcripts),
  ADR 0009). New crate `sintra-riva` (Riva ASR gRPC over tonic with rustls,
  vendored MIT protos), `sintra-speech cloud` to try a key and time the round
  trip, `GET`/`PUT /api/v1/speech/recognition` and a Recognition tab in the
  dashboard settings with the key field.
- Expressive speech ([docs/voice.md](docs/voice.md#expressive-speech)): on
  voice turns the agent may mark up its reply with mood (`[радостно]`/`[happy]`,
  `[грустно]`/`[sad]` and five more), volume (`[тихо]`, `[громко]`,
  `[шёпотом]`), pace (`[быстро]`, `[медленно]`), pauses (`[пауза 400]`) and
  ten synthesized sound effects (`[звук:смех]`, `[sound:fanfare]`,
  `[sound:drumroll]`...). Pace goes to Piper; pitch, gain with a soft limiter
  and the whisper are applied to the audio in the core, so the speech
  protocol is unchanged. Unknown tags are dropped, never spoken; text
  channels get replies without tags.
- `[voice] expressive`, `expressive_sounds` (both on by default, also in the
  dashboard) and `sounds_dir` for WAV files that replace sounds by name.
- `sintra voice-test --say "<text with tags>" --out file.wav` renders a
  marked-up reply as a voice room plays it.
- `PromptSection::spoken_section` adds a system block to voice turns only.
- Long-term memory per person (`sintra-memory`, [docs/memory.md](docs/memory.md)):
  short facts and a profile (home city, time zone, name to use, «ты»/«вы»,
  language, tone, reply length) in `sintra.db` with an FTS5 index. Tools
  `memory.remember`, `memory.recall`, `memory.forget`, `memory.list` and
  `profile.set` reach only the caller's own memory; secrets such as passwords
  and card numbers are refused; a repeated key or wording updates the fact.
  Each turn gets a budgeted block with the speaker's profile, keyed, pinned and
  matching facts, never another person's, through the new `TurnContext` hook
  (`Agent::with_turn_context`).
- `weather.now` and `weather.forecast` default to the asker's home city before
  `[tools.weather] default_location`; `time.now` to their profile time zone,
  then `people[].timezone` from `acl.toml`.
- `[memory]` (`enabled`, `max_facts_per_person`, `prompt_budget_chars`,
  `prompt_facts`, `auto_remember`) and `[agent.persona]` (`name`,
  `personality`, `tone`); a person's tone overrides the persona's.
- `/memory`, `/memory forget N` and `/profile` in Telegram and Discord.
- `/api/v1/memory` endpoints and a dashboard Memory page; a Persona tab in the
  settings.
- Voice conversation: after a reply its speaker (or anyone, with
  `voice.follow_up_scope = "room"`) goes on without the name for
  `voice.follow_up_seconds` (8 s), renewed on every exchange and ended by
  «пока», «спасибо, всё», "that's all" or someone else calling Sintra by name;
  filler such as «ага», «ну», «блин» is ignored in the window.
- Chat mode: «Синтра, давай поболтаем» / "let's chat" lets every listed
  speaker talk without the name until «хватит болтать», `voice.chat_idle_minutes`
  of quiet (3) or everyone leaving; it is announced on and off.
- Interruptions: talking over a reply for `voice.barge_in_ms` (300 ms) stops
  the speech and cancels the agent turn; anyone listed may interrupt
  (`voice.barge_in_scope = "answered"` limits it to the person answered). What
  was heard stays in the history marked `[interrupted]`, and the interrupting
  phrase is the next request without the name. «стоп», «хватит», «замолчи»
  while Sintra speaks silence it without a new turn.
- Voice replies are streamed: each sentence is synthesized as soon as the
  model has written it. A voice-only system prompt asks for short spoken
  replies without Markdown, links or emoji, and voice requests carry the
  speaker's name for rooms with several people. A bare name is answered with
  «Да?» / "Yes?".
- `Channel::reply_stream` and `ReplyStream` for channels that deliver a reply
  while it is written; `Agent::run_spoken`; `record_interrupted`.
- `sintra voice-test --reply TEXT` speaks an agent reply clause by clause and
  reports the first audio against synthesizing it in one piece.
- Config: `voice.follow_up_seconds`, `voice.follow_up_scope`,
  `voice.chat_idle_minutes`, `voice.barge_in_scope`, `voice.barge_in_ms`,
  editable in the dashboard.
- Tools: `web.search` (SearXNG, Brave, Tavily, DuckDuckGo HTML; providers in
  order, rotating keys) and `web.fetch` (readable text through dom_smoothie,
  behind an address guard: private, loopback, link-local, CGNAT, multicast
  and reserved IPv4 and IPv6 ranges refused, the checked addresses pinned for
  the connection, every redirect re-checked, byte cap, time limit, text
  content types only).
- Tools: `weather.now` and `weather.forecast` through Open-Meteo, `calc`
  with units (fend), `currency.convert` (ECB rates through Frankfurter,
  open.er-api.com for the rest, cached six hours), `time.world` by place
  name, and `note.*` / `list.*` kept per person in `sintra.db`. Replies are
  short and in the asker's language. See `docs/tools.md`.
- Config: `[tools]` with `groups`, `[tools.web]` (provider order, SearXNG URL,
  key names, limits) and `[tools.weather] default_location`; names starting
  with `BRAVE_API_KEY` or `TAVILY_API_KEY` are refused as LLM provider keys.
- Gateway: `/api/v1/config` includes `tools` with the status of each search
  key; the dashboard has a Tools tab.
- Voices: the catalog has 19 Piper voices (ru: dmitri, denis, irina, ruslan;
  en-US: ljspeech, amy, amy-low, kristin, lessac, joe, john, norman, bryce,
  ryan; en-GB: alba, cori, jenny, alan, northern-male), each SHA-256 pinned
  with speaker, gender, quality, dataset licence (non-commercial ones flagged)
  and a loudness gain. `sintra-speech voices list`, `say --voice --speed` and
  `probe --voice`.
- Voices per person and per room, kept per language in `sintra.db` (scope
  `voice_pref`): phrases «смени голос на Ирину», «говори мужским голосом»,
  «говори быстрее», "switch to the female voice", "speak slower", the typed
  `/voice`, and agent tools `voice.set_voice`, `voice.set_room_voice` and
  `voice.list_voices` behind the ACL.
- Engine: voices load on first use into an LRU bounded by
  `speech.tts_memory_mb` (300 MB on `pi4`); an unknown, foreign or missing
  voice falls back to the language's default with a warning.
- Config: `speech.tts_rate` (50-200 %), `speech.tts_normalize` and
  `speech.tts_memory_mb`.
- Gateway: `GET /api/v1/speech/voices`, `PUT /api/v1/speech/voices/settings`,
  `POST /api/v1/speech/voices/{name}/download` and
  `GET /api/v1/speech/voices/{name}/preview`; the dashboard's Settings has a
  Voices tab with downloads, previews, default voices and a speed slider.
- Scheduler: new crate `sintra-scheduler` with timers, alarms, reminders and
  agent tasks, one-shot, every interval or cron, in an IANA zone per job,
  person (`timezone` in `acl.toml`) or `[scheduler] timezone`. Jobs are kept
  in `sintra.db` (`scheduled_jobs`); the runner sleeps until the next due job,
  and after a restart runs one-shot jobs up to `grace_seconds` late and
  reports older ones as missed ([docs/scheduler.md](docs/scheduler.md)).
- Tools: `timer.set`, `timer.list`, `timer.cancel`, `alarm.set`,
  `alarm.list`, `alarm.cancel`, `reminder.set`, `reminder.list`,
  `reminder.cancel`, `schedule.task` and `message.send`. Results go to the
  same chat or topic, a direct message, or the Discord voice room
  (`deliver_to`), with direct messages as the fallback. Capabilities
  `remind.others` and `message.others` guard other people.
- Timer phrases in Russian and English («поставь таймер на 5 минут», «сколько
  осталось на таймере», "set a timer for 10 minutes") are answered without
  the LLM in chats and voice rooms.
- Discord voice: a two-tone chime, ducked music and a spoken announcement for
  jobs asked by voice; Discord and Telegram adapters send direct messages
  (`user:<id>` conversations).
- Chat command `/reminders` lists the sender's jobs; `/reminders <number>`
  cancels one.
- Gateway: `GET /api/v1/schedule` and `DELETE /api/v1/schedule/{id}`; the
  config view has `scheduler`. Dashboard: a Schedule page and a Schedule tab
  in Settings.
- Config: `[scheduler]` with `enabled`, `grace_seconds`,
  `max_jobs_per_person` and `timezone`.
- LLM: provider kind `chatgpt` and the "ChatGPT (Codex) account" preset: a
  ChatGPT Plus or Pro plan through the Codex backend's Responses API, with
  streaming, tool calls and the usual fallback and cooldowns.
- CLI: `sintra auth login chatgpt` (device code by default, `--browser` for
  the localhost:1455 callback or a pasted redirect), `sintra auth status`,
  `sintra auth logout chatgpt` and `sintra auth import-codex`.
- Gateway: `/api/v1/auth/chatgpt` and `/api/v1/auth/chatgpt/device`; the
  dashboard's provider editor signs the account in with a device code.
- Tokens live in `chatgpt-auth.json` (mode 0600) beside `sintra.toml` and are
  refreshed before expiry and after HTTP 401, once for concurrent turns.
- Discord voice rooms survive a restart or crash: the channel, music queue,
  current track position, pause and volume are saved in `sintra.db`
  (`runtime_state` table, `StateStore` port) and restored when Discord is
  ready, if people are still in the channel and the bot may connect. `/leave`,
  leaving when alone and being disconnected forget the room; `SIGTERM` keeps
  it, so `systemctl restart` resumes.
- Config: `voice.restore` (default `true`) and `voice.restore_max_age_minutes`
  (default 360), editable in the dashboard.
- Voice rooms log a `voice room summary` at INFO every 30 s when something
  happened, each final transcript's decision and length at INFO (the text at
  DEBUG), and each listed speaker heard; `docs/voice-troubleshooting.md`
  explains every line.
- `SpeechPort::start` and `SpeechPort::link` (`SpeechLink`).
- Music: Spotify track, album and artist links resolve through the public
  page metadata (or oEmbed) to "Artist - Title" and play from SoundCloud or
  YouTube; playlists say they are unsupported. Nothing is streamed from
  Spotify.
- Music: play requests typed in a Discord chat and addressed to Sintra
  («Синтра, включи джаз») run through the voice fast-path grammar without the
  LLM, under the same `music.play` check.
- Config: `[music] default_request`, what "play some music" plays when there
  is nothing to repeat.
- MCP: `sintra-mcp`, an `rmcp` client for stdio and streamable HTTP servers
  in `[[mcp.servers]]`. Tools are `mcp.<server>.<tool>` with capability
  `mcp.<server>` and risk `act` by default (both per tool), tainted output cut
  at `max_output_chars`; secrets as `${NAME}` in `env` and `headers`;
  reconnect with backoff from 2 s to 5 min; per-server state in
  `GET /api/v1/status`.
- MCP: hidden and deferred servers stay out of the tool list; `tools.search`
  ranks their tools with SQLite FTS5 and offers the matches for
  `mcp.promote_turns` more turns.
- Skills: `sintra-skills` reads `SKILL.md` from `skills/` beside the config,
  `~/.local/share/sintra/skills` and the builtin `skill-creator`; the prompt
  lists them and `skills.read` loads one; `/use <skill>` in every chat.
- CLI: `sintra mcp add|list|show|test|remove` and
  `sintra skills list|install|remove`; installs from GitHub show a preview
  with SHA-256 and ask for confirmation (`--yes` for scripts), recorded in
  `skills.lock`.
- Gateway: `/api/v1/mcp`, `/api/v1/mcp/servers/{name}`, `/api/v1/mcp/test`,
  `/api/v1/skills`, `/api/v1/skills/install` and `/api/v1/skills/{name}`;
  the dashboard has MCP and Skills pages.
- Tools: `ToolSource` for tools that appear at run time and `PromptSection`
  for extra system prompt text; the tool list is rebuilt every round.

### Changed
- Default models depend on the profile (`catalog::default_for` takes it);
  `desktop` now keeps 1500 MB of voices instead of 1200 and turns the second
  pass on.
- Hotwords also work with character vocabularies (GigaAM) and cased BPE
  vocabularies (Parakeet), which get both "Sintra" and "sintra".
- `agent.summary_after_tokens` is replaced by `agent.context_budget`: the old
  key still loads but is ignored and dropped on the next save. The summary
  note's header now says that the user's standing requests in it still apply.
- Dashboard redesign ([docs/dashboard.md](docs/dashboard.md)): the tweakcn
  `vercel` theme with self-hosted Geist fonts, light, dark or system theme
  chosen in the header; a sidebar with grouped pages that collapses to icons;
  a header with breadcrumbs, a live gateway badge and theme and language
  menus; a Ctrl+K command menu; a new sign-in page. The overview gets status
  cards for the gateway, chat channels, providers and speech, the next
  scheduled jobs and MCP server states. Settings sections are listed in groups
  beside the form with a sticky save bar. Every page has the same header,
  skeletons and empty states, and actions confirm with toasts. The API is
  unchanged.
- The dashboard chat and `sintra chat` act as the `acl.toml` owner (the
  first person with the `owner` role) instead of the principals `dashboard`
  and `cli`, so they share the owner's memory, notes, lists and reminders
  with their Telegram, Discord and voice accounts. Records kept under the old
  ids move to the owner at start; without an owner the old ids stay.
- Speech protocol version 2: `Synthesize` carries optional `voice` and
  `speed`. Version 1 cores and engines are refused at `Hello`; upgrade
  `sintra` and `sintra-speech` together.
- The model catalog moved to `sintra-speech-protocol` so the core and the
  gateway read it too.
- Music: play requests answer at once ("searching…", place in the queue);
  the search runs in the background, two at a time per room, keeps request
  order, is cancelled by `/stopmusic` and leaving, and ends with a notice in
  the text channel it came from, or spoken for spoken requests. `/queue`
  lists requests still searched, and a restart searches them again.
- Music: requests are classified as station, mix, specific track, link or
  generic. Genre synonyms (реп, рэп, хип-хоп, rap) share a radio tag; a genre
  with a modifier («реп классика», "90s hip hop") searches the catalogues for
  a mix; a specific track picks the best title match of five results across
  Cyrillic and Latin spellings; radio stations are ranked by last check,
  bitrate and votes. Catalogue sources follow the `[music] sources` order.
- Music: a request naming nothing («включи музыку») resumes, repeats the last
  request or plays the default instead of searching for the word.
- Music: a repeat of the same request, or of the same found track, by the same
  person within 10 s is added once.
- Agent and `music.play`: artist and track names are passed verbatim, however
  they read.

### Fixed
- Voice: a reply is interrupted only by recognized words over it, not by
  noise. Loudness and the engine's voice detection no longer stop it on
  their own; a partial transcript must hold two words, or one word of three
  letters after a loud stretch.
- Logs: songbird's `RTCP decryption failed` warnings, printed with the whole
  receive state for every RTCP packet, are kept at `error`.
- Discord voice: a room registers its receive handlers before joining.
  Discord announces each speaker's SSRC once per connection, right after
  it comes up, and an announcement that arrived before the handlers was
  lost for the life of the room, so nobody already in the channel was
  heard and nothing was logged.
- Discord voice: when a speaker is announced but none of their audio
  decrypts for 10 s (the DAVE session or their decryptor is not ready),
  the room warns and renews its voice connection, at most every 2 minutes.
- Speech: `sintra serve` starts `sintra-speech` when the Discord adapter
  comes online, also when Discord was enabled from the dashboard after
  start; before, the engine was only started if Discord was on at launch.
- Speech: audio for an engine that is not connected logs one warning per
  outage with the last connection error instead of nothing.
- Voice addressing: a name glued to the next word («синтратест») is split,
  and a standalone name in the middle of a run-on transcript addresses what
  follows it; typed messages keep the stricter rules.
- Logs: `stream_lib` (songbird's HLS reader) is kept at `error` unless
  `SINTRA_LOG` names it; it warned hundreds of times a second when a
  SoundCloud track ended.
- Music: yt-dlp and ffmpeg run quiet with stderr captured; a decoder failure
  is logged once as a warning, and skips and stops no longer print broken
  pipe errors.
- Music: a track queued while speech ducked the music could stay at the
  ducked volume.

## [0.2.0] - 2026-12-10

### Added
- Discord voice (channels): `/join`, `/leave`, following the owner
  (`voice_auto_join`) and leaving after `voice_idle_minutes` alone; per-user
  receive mapped from SSRC to the Discord account, listed speakers streamed
  as 16 kHz frames to the speech port, unknown ones ignored; final
  transcripts through `VoiceRouter` to fast commands or agent turns with
  `Modality::Voice`; spoken replies clause by clause with music ducking and
  barge-in; music queue from radio (with failover between stations) and
  yt-dlp; `/play`, `/pause`, `/resume`, `/skip`, `/stopmusic`, `/np`,
  `/queue` and `/volume` as slash and typed commands.
- Config: `voice.speech_loopback`, `music.ytdlp`, and `voice`,
  `voice_auto_join` and `voice_idle_minutes` in `[channels.discord]`; the
  dashboard keeps them on save.
- Music and voice tools: `music.play`, `music.stop`, `music.pause`,
  `music.resume`, `music.skip`, `music.volume`, `music.queue`, `voice.join`
  and `voice.leave` over the `VoiceControl` port, each gated by the
  capability of its name; `ToolContext::origin` tells a tool which chat
  account and conversation called it.
- `InboundSink::permits` checks a capability for actions without a turn;
  `Directory::accounts_with_role` and `Directory::locale`.
- Music sources (media): `RadioBrowser` (radio-browser.info mirrors with
  failover, tag search for genres, MP3 stations), `YtDlp` for YouTube,
  SoundCloud and links, and `MusicCatalog`, which tries the routed sources
  in order.
- Speech port (voice): `SpeechPort` with `LoopbackSpeech` (logs, answers
  synthesis with a tone) and `SocketSpeech` (Unix socket client of
  `sintra-speech` with reconnect and stream replay) over the shared
  `postcard` framing of `sintra-speech-protocol`.
- `SpeakerPipeline`: 48 kHz stereo to 16 kHz mono 20 ms frames with `rubato`;
  `Framer`; `VoiceRouter` applying listening modes, addressing and the fast
  path to final transcripts.
- Feature-parity plan against picoclaw in `docs/parity/`: a matrix of its
  features with Sintra's status and decision, and phases P1–P9.
- Token streaming (llm): `Provider::stream` over server-sent events for
  OpenAI-compatible and Anthropic providers with a 90 s idle timeout and a
  non-streaming fallback when a provider refuses; `ProviderChain::stream`
  falls back only before the first delta.
- Provider cooldowns (llm): `Cooldowns` keyed by provider and model with
  exponential backoff per error class, shared across chain rebuilds; cooling
  providers are skipped unless all are cooling.
- Two jittered retries of an unavailable provider before the chain moves on.
- Prompt caching: Anthropic `cache_control` on the system prompt block and
  OpenAI `prompt_cache_key` for `api.openai.com`.
- Error classes `billing` and `context_overflow` in `ProviderError` and the
  provider test API.
- `[agent]` section in `sintra.toml`: `max_tool_rounds` (default 6, 1–30),
  `history_messages`, `summary_after_tokens` and `summary_keep_messages`;
  `GET /api/v1/config` returns it and the dashboard sends it back on save.
- Agent events: `Agent::run_observed` streams a turn to an `AgentObserver`
  (closure or channel) as text deltas, tool start and end with status, usage
  and done; `Agent::run` is unchanged.
- Rolling summary: past `agent.summary_after_tokens` estimated tokens, older
  history is summarized into one system note stored with the session; a
  context overflow drops the older half of the history and retries once.
- Heuristic token estimator (`estimate_text`, `estimate_messages`) in
  `sintra-llm`.
- Cancellable turns: `Agent::run_until_cancelled` stops a turn when its
  `CancellationToken` fires and returns `TurnError::Cancelled` without
  touching the history.
- `ProviderChain::preferring` builds the chain with one provider moved to the
  front over the same cooldowns; `ProviderChain::providers` lists them.
- Native command menus (channels): `COMMAND_MENU` with English and Russian
  descriptions; Telegram registers it with `setMyCommands` (default, `en`,
  `ru`), Discord as global application commands answered by a deferred reply
  that the host's answer edits. `InboundEvent` and `OutboundMessage` carry an
  opaque `reply_handle` for that.
- Chat commands (host): `CommandService` answers `/start`, `/help`, `/clear`,
  `/stop`, `/context`, `/btw`, `/model [name]` and `/status` before the
  agent, in Russian or English by the principal's locale, for Telegram,
  Discord and the dashboard chat; unknown `/words` reach the agent. `/stop`
  cancels the conversation's running turn through a `CancellationToken` and
  drops the queued messages; `/model <name>` puts a configured provider first
  for one conversation and needs the `command.model` ACL capability.
- `[speech]` section in `sintra.toml` (config): socket, optional TCP address,
  models directory, loaded languages, default language, STT and TTS model per
  language, thread counts and end-of-turn silence; `Profile::stt_threads`.
- Speech protocol transport (speech-protocol): length-prefixed `postcard`
  frames (`read_frame`, `write_frame`, 1 MiB limit) over a Unix socket (mode
  0600, stale sockets replaced) or TCP (`Endpoint`, `EndpointListener`).
- `sintra-speech` binary: local Silero VAD, streaming zipformer STT and Piper
  TTS through sherpa-onnx for Russian and English, served over the speech
  protocol with one thread per stream, a cap on parallel decodes, a per-stream
  queue that drops and reports late frames, and an ordered, cancellable
  synthesis queue. `serve`, `models list|download|verify` (archives from the
  k2-fsa/sherpa-onnx releases with pinned SHA-256 and a per-file manifest),
  `say`, `transcribe` (prints the real-time factor and memory) and `probe`.
- Release archives contain `sintra-speech`, `libsherpa-onnx-c-api.so` and
  `libonnxruntime.so`.
- `docs/speech.md` and ADR 0008.
- `sintra serve` starts `sintra-speech` when Discord with voice is on and
  restarts it with backoff from 1 s to 60 s (`SpeechProcess`,
  `SocketSpeech::supervising`); nothing is started while another engine
  answers on the socket or when `[speech] tcp` points elsewhere.
- `sintra voice-test <wav>`: one voice turn without Discord. The recording is
  fed as 48 kHz stereo Discord packets through the `SpeakerPipeline` to the
  local engine; the transcript, addressing, fast command and timings are
  printed and the reply is synthesized locally (`--reply-out`). Backed by
  `VoiceTrial` and `resample` in `sintra-voice`; WAV files through `hound`.
- `[speech]` keys `name_boost` (default 5), `spawn` (default true) and
  `binary`; a dashboard save keeps the whole `[speech]` section.
- `sintra-speech` biases each recognizer toward the assistant's name with
  sherpa-onnx hotwords (`speech.name_boost`); Russian synthesized commands
  heard with the name went from 1 of 5 to 4 of 5.
- Addressing accepts a word one letter off a name, with the same first
  letter, at the start of a phrase; the fast path drops "пожалуйста" or
  "please" right after the play verb ("включи, пожалуйста, джаз").
- "centra" is a built-in spelling of the name (the English recognizer's), a
  leading cut-off fragment such as "'s" is skipped before the name, and "play
  some jazz" searches for "jazz".

### Changed
- `sherpa-onnx` is pinned to `=1.13.8` with shared libraries instead of 2.0.3:
  2.x no longer bundles the espeak-ng phonemizer Piper voices need (ADR 0008).
- Speech protocol messages: `Hello` carries the client name, `Ready` the server
  name and loaded STT and TTS languages; new `Health`, `SetLocale` and
  `Dropped`; `Final` carries `TranscriptInfo` (timings, rough confidence);
  `Speech` states its `sample_rate`; `Error` names its stream or request.
- `ChannelHost::new` and the gateway's `ChatService::new` take a shared
  `CommandService`; `ChannelRegistry::send` takes an `OutboundMessage`.
- `POST /api/v1/chat` answers commands itself and returns 409 for a turn
  cancelled by `/stop`.

### Fixed
- Discord voice: a synthesis request the engine never answers (engine died,
  reconnect, lost events) no longer blocks the room's speech queue and
  leaves the music ducked; clauses have a deadline, and rooms drop pending
  ones when `SocketSpeech` announces a new connection with its `Ready`.
- Discord voice: a reply that cannot be spoken goes to the asker by direct
  message instead of the voice channel's chat, which bypassed the audience
  the ACL checked; a voice reply is dropped if the bot moved channels.
- Discord voice: commands from chats, slash commands and tools run only in
  the caller's own voice channel and are checked against its audience.
- Discord voice: the silence tail follows `[speech] end_of_turn_ms` (plus
  700 ms), so values above 1 s no longer merge consecutive phrases.
- Discord voice: a refused or lost speech stream stops getting audio and is
  reopened after 30 s; streams of people silent for 5 minutes are closed.
  `sintra-speech` reports an unknown stream once instead of every frame.
- Music: queuing a yt-dlp track no longer holds the call lock while yt-dlp
  reads metadata; yt-dlp results whose locator is not an http(s) URL are
  dropped, so remote content cannot inject yt-dlp options.

## [0.1.0] - 2026-12-10

### Added
- Cargo workspace with domain crates: shared kernel, identity, LLM, tools,
  channels, media, voice, config and the speech protocol.
- Access policy from `acl.toml` with roles, capability globs, assurance levels,
  confirmations and audience limits (identity).
- LLM provider port and a fallback chain over OpenAI-compatible providers (llm).
- Music source port, source router and a Russian-English genre dictionary (media).
- Addressing by name and fast-path grammars for music, volume and transport
  commands in Russian and English (voice).
- `sintra check-config` and `sintra parse` commands.
- `sintra.toml` schema with hardware profiles and strict validation: unknown keys,
  empty provider fields and repeated names, modes or sources are rejected;
  `configs/sintra.example.toml` is checked by a test.
- `sintra serve` and the `sintra-gateway` crate: a bearer-token JSON API
  (`/api/v1/status`, `/api/v1/config`, `/api/v1/parse`), `/healthz` and static
  files for the web dashboard (`--web-dir`).
- Real LLM calls: OpenAI-compatible and Anthropic adapters with tool calling,
  usage and the chain's error classes; keys are read per request.
- `sintra-agent`: the agent loop with ACL checks, JSON Schema validation of tool
  arguments, untrusted-output tagging, a tool-round limit and in-memory chat
  sessions; the built-in `time.now` tool.
- `sintra chat` and the dashboard chat screen (`POST /api/v1/chat`), and a
  provider test (`POST /api/v1/providers/test`) behind a "Test" button.
- Settings from the dashboard: `PUT /api/v1/config` saves `sintra.toml`
  atomically and applies it at once; provider keys go to `sintra.secrets.toml`
  (mode 0600, write-only through the API, environment wins); see ADR 0007.
- `sintra-catalog`: 24 provider presets (NVIDIA NIM, Gemini, Groq, OpenRouter,
  cloud APIs and local Ollama, LM Studio, llama.cpp, vLLM) and models with tool
  calling, reasoning, modalities, limits and prices from models.dev, cached for
  six hours.
- `preset` field for LLM providers and the `--secrets` flag of `sintra serve`.
- Web dashboard in `web/` (React, shadcn/ui, cosmic-night theme): token sign-in,
  overview of status, profile, LLM chain and listening settings, and a phrase
  playground; Russian and English, light and dark.
- Architecture, voice, music, provider and configuration docs, and ADRs 0001-0006.
- English and Russian READMEs with a banner.
- People in `acl.toml`: `[[people]]` with roles, an optional locale and
  `<channel>:<id>` accounts, and an optional `[guests]` role; `Acl` and the
  `Directory` resolve a channel sender to a principal (identity). Repeated ids,
  malformed or repeated accounts and unknown keys are rejected;
  `configs/acl.example.toml` is checked by a test. Without the file only the
  owner uses tools and channel messages are ignored.
- Chat history in SQLite (`sintra.db`, `--db`): the `HistoryStore` port with
  `SqliteHistory` (WAL, 40 messages per conversation, 500 conversations) and the
  in-memory `SessionStore`; the dashboard chat survives a restart and
  `sintra chat --session <name>` continues a conversation.
- `[channels.telegram]` and `[channels.discord]` switches (off by default) with
  bot tokens `TELEGRAM_BOT_TOKEN` and `DISCORD_BOT_TOKEN` from the environment
  or the secrets file; providers may not use these names as `api_key_env`.
- `sintra-host`: the channel host (sender resolution, one turn at a time per
  conversation, history, localized "model unavailable" reply) and the channel
  supervisor that starts, stops and restarts adapters as the configuration and
  tokens change; `GET /api/v1/status` lists each channel's state.
- `--acl` and `--db` for `sintra serve` and `sintra chat`.
- Reply splitting at paragraph, line or space boundaries for platform message
  limits (channels).
- Telegram adapter (cargo feature `telegram`, on by default): long polling over
  rustls through teloxide; private chats are always answered, groups when the
  bot is mentioned, replied to or called by a name from `voice.names`; typing
  indicator, replies split at 4096 characters, group size from Telegram for the
  reply's audience; errors never carry the token. Setup in `docs/channels.md`.
- Discord text adapter (cargo feature `discord`, on by default): the serenity
  gateway over rustls with the Guild Messages, Direct Messages and Message
  Content intents; direct messages are always answered, server channels and
  threads when the bot is mentioned, replied to or called by a name from
  `voice.names`; typing indicator, replies split at 2000 characters, the
  server's member count for the reply's audience; a rejected token or a
  missing Message Content intent shows as the channel's error without the
  token. Setup in `docs/channels.md`.
- Dashboard: a Channels tab in Settings for Telegram and Discord (Connect
  switch, write-only bot token stored or removed through `/api/v1/secrets`,
  live state with the error reason, link to the setup guide) and a chat
  channels card on Overview; both poll `/api/v1/status`. `GET /api/v1/config`
  reports each channel's `token_name` and `token_source`.
- `GroupAddressing` (channels) and `Addressing::strip_typed` (voice): the name
  or mention is removed from a typed message without normalizing the rest.
- Release workflow, run only for `v*` tags or by hand: formatting, clippy,
  tests, the minimum Rust version, the 300-line limit and the dashboard build,
  then Linux x86-64 and arm64 archives (glibc 2.31+, cross-compiled with
  cargo-zigbuild) with the dashboard and SHA256SUMS on a GitHub release.
  Pushes and pull requests run no CI.

### Fixed
- Dashboard: "Remove stored key" under a provider key stretched across the
  whole field; it is now a compact button aligned to the left.
- Discord: replies no longer ping anyone. Mentions in the model's text, such
  as `@everyone`, `@here`, roles or users, are sent with no allowed mentions,
  so a guest or injected content cannot make the bot ping a server.
- Discord: a start that ran past the supervisor's 30-second limit could leave
  its gateway running unseen, and the restarted channel then answered every
  message twice. The connection is now kept from the moment it opens and
  closed however the start ends, and the token check is limited to 5 seconds.
- Telegram: replies with many emoji were rejected as too long, because the
  split counted characters while Telegram counts UTF-16 units. Telegram
  replies are now split by UTF-16 length (`split_message_by`, `Measure`).
- Telegram: an idle bot reported network errors and was restarted over and
  over, because the 25-second long poll outlived the client's 17-second
  request timeout. The long poll now lasts 10 seconds.
- Telegram: in a forum group, replies went to the General topic and all topics
  shared one history. Each topic is now its own conversation
  (`<chat id>/<topic id>`), and replies and the typing indicator go to it.
- Channels: a group whose member count could not be read counted as an
  audience of 2, so a rule with `max_audience` of 2 or more allowed tools in a
  group of any size, and the failed lookup was cached for ten minutes. An
  unknown size now fails every `max_audience` check, failed lookups are not
  cached, expired counts are dropped and the cache is capped at 1024 groups.
- Channels: the group member count was fetched for every addressed message,
  even from senders `acl.toml` ignores, stalling the Telegram poll loop. It is
  now fetched only for senders the host answers (`InboundSink::knows`).
- `configs/acl.example.toml` answered every stranger as a guest, so the
  documented way to find your account id in the log never worked and anyone
  could spend the owner's LLM quota. `[guests]` and the guest rule are now
  commented out.
- `sintra.db` and its `-wal` and `-shm` files were created under the process
  umask, often readable by every local account. They are now 0600 on Unix,
  and an existing database is narrowed at start.
- Chat history: the 500-conversation limit was shared, so strangers' channel
  chats could push the dashboard's and the terminal's conversations out of
  `sintra.db`. Each namespace (`dashboard`, `cli`, each channel) now keeps
  its own 500.
- Channels: when a conversation's history could not be read, the turn still
  ran and its save replaced the stored conversation with that one exchange.
  The history is now left untouched when it could not be read.
- Channels: every inbound message became a task with no limit, so a guest
  could queue thousands of agent turns and use up the owner's LLM quota.
  Now each conversation runs one turn with at most 3 waiting (later ones are
  dropped with a one-time "busy" reply), people other than the owner are
  rate-limited per principal (guests more strictly), and at most 4 channel
  turns run at once. Limits are in `docs/configuration.md`.
- Channels: messages of one conversation could be answered out of order,
  because each spawned task raced for the conversation's lock. They now queue
  in the order the adapter received them.
- Dashboard: channel states kept showing "connected" with no hint while the
  server was unreachable, and an older poll could overwrite a newer answer.
  A failed poll now shows that the states may be out of date, and only the
  newest answer is applied.
- Channels: a reply that hung (a half-open connection, a long Telegram flood
  wait) kept one of the 4 turn slots and its conversation's lane, so four of
  them stopped every channel. Delivery now runs after the slot is released and
  gives up after 60 seconds, and Telegram flood waits over 30 seconds drop the
  reply. Release builds abort on panic, which the lane guard's notes now say.
- `sintra serve` ignored Ctrl-C while the channel supervisor waited on a
  platform that did not answer (up to 30 seconds per channel). Shutdown now
  cancels a reconcile in progress and stops the running channels at once.
- Telegram: when polling failed for good, the restarted channel asked from
  offset 0 and answered updates it had handled but not yet confirmed a second
  time. The offset now outlives the adapter, per bot, and is also confirmed
  when polling stops on a fatal error.
- Discord: REST calls (replies, typing, member counts) had no timeout, so a
  half-open connection hung the conversation for good. They now fail after
  20 seconds (10 to connect). A shard serenity still started after the
  channel was closed answered messages next to the restarted channel; the
  closed channel's handler now ignores events and closes such a shard.
- Dashboard: on a phone the five settings tabs spilled past their row (the
  Russian labels at 390 px, both languages at 360 px). The row now scrolls.
- Dashboard: a channel status poll that hung was never cancelled, so a new
  one piled up every three seconds, the states never showed as out of date
  and the browser's connection limit stalled Save. Polls now time out after
  six seconds, are cancelled on leaving the page, and the timer skips a tick
  while one is pending.
- Dashboard: after flipping a channel's Connect switch, the hint under it
  still described the saved state ("Receiving messages" for a channel being
  switched off). It now says the change takes effect after Save.
- Dashboard: both channel cards announced the same "Connect" and "Bot token"
  controls with nothing to tell them apart; each card is now a group named
  after its channel. The spinner in a "connecting" badge no longer reads
  "Loading" in English over the localized state.
