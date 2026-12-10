# Music

Sintra plays music into a Discord voice channel and changes the volume on
command, like a smart speaker.

## Commands

The fast path handles these without the LLM, in Russian and English:

| Phrase | Result |
|---|---|
| «Синтра, включи джаз», "play some jazz" | Genre: internet radio first |
| «включи рок на радио», "play rock on the radio" | Only the named source |
| «включи радио», «включи радио джаз» | Radio; «радио» counts only alone or before genre words |
| «включи Кино со спотифая» | Spotify, if enabled |
| «пауза», «продолжи», «стоп», «следующую» | Transport |
| «громче» / «тише», "turn it up" | ±10 % |
| «чуть громче» / "a bit quieter" | ±5 % |
| «намного громче» / "much louder" | ±25 % |
| «громче на 20», "turn the volume down by 5" | ±20 %, −5 % |
| «громкость сорок», "volume 40" | Set 40 % |
| «громкость семь» | Values up to 10 use a 0-10 scale: 70 % |
| «громкость пять процентов», "volume 5%" | Set 5 % |
| «выключи звук», «включи звук» | Mute, unmute |
| «что играет», "what's playing" | Announce the current track |

Rules that keep titles and other requests intact:

- After a play verb the rest is a title unless it is only a volume phrase:
  "play louder than words" plays the song, «включи погромче» is +10 %.
- Source phrases count only at the end: "play video killed the radio star"
  and «включи радио гага» are titles.
- «включи свет», "turn on the lights" and other devices are left to the agent.
- The name addresses Sintra at the start, when set off by commas
  («включи, Синтра, джаз»), or as the bare last word in the nominative
  («включи джаз синтра», but not «включи песню про синтру»).

`sintra parse "<phrase>"` shows how a phrase is understood.

The ceiling for volume commands is `voice.volume_ceiling` (default 100, at most
150). Levels above 100, such as «громкость сто двадцать», are capped by it.

In Discord the same actions are slash or typed commands (`/play`, `/skip`,
`/pause`, `/resume`, `/stopmusic`, `/np`, `/queue`, `/volume`), and the LLM
has them as tools (`music.play`, `music.stop`, `music.volume`,
`music.queue`, ...). See [channels.md](channels.md#voice).

After a restart or crash the queue, the current track's position, pause and
volume come back with the voice channel, if people are still in it and the
state is at most `voice.restore_max_age_minutes` old (default 6 h). `/leave`
forgets them. See [voice.md](voice.md#state-across-restarts).

## Sources

| Source | How | Default | Notes |
|---|---|---|---|
| Internet radio | radio-browser.info API | On | Search by tag (`jazz`), country or language. Most stations are MP3; HE-AAC and HLS stations go through ffmpeg |
| SoundCloud | yt-dlp | On | Streams are AAC HLS. Go+ tracks play as 30 s previews without the owner's Go+ login |
| YouTube | yt-dlp | On | Needs a JavaScript runtime for yt-dlp (QuickJS is the lightest; Deno is the default) and Python 3.11+ |
| Local files | Music folder | On | Indexed into SQLite FTS5 |
| Spotify | librespot | **Off** | See below |

`MusicCatalog` asks the sources `SourceRouter` picks, in order, for up to
three candidates and stops at the first source that has any. When every
source fails, the first failure is reported.

- `RadioBrowser` searches `/json/stations/search` on the public mirrors
  (`de1`, `fi1`, `de2`, `nl1`), 6 s per mirror, starting from the one that
  answered last. Genres search by tag, other text by station name, and an
  empty request («включи радио») takes the most clicked stations. Only MP3
  stations are listed, because songbird decodes MP3 without ffmpeg.
- `YtDlp` runs `yt-dlp --dump-json --flat-playlist -- ytsearch3:<query>`
  (`scsearch3:` for SoundCloud, the URL itself for links) with a 25 s limit.
  Without the program the error says to install yt-dlp; playback runs it
  again for the stream URL.

Genre words are translated to English tags (`джаз` → `jazz`, `русский рок` →
`russian rock`) by `GenreDictionary`.

## Spotify

Spotify is an opt-in plugin, off by default, because:

- **It breaks Spotify's rules.** The Spotify Developer Policy forbids AI
  assistants and voice control (III.3) and playing one source to several
  listeners at once (III.4), which is what a Discord voice channel is. librespot
  is an unofficial client. The account owner takes this risk.
- **It breaks often.** In August 2026 Spotify stopped accepting stored
  credentials issued to third-party client ids. The fix (OAuth device
  authorization, librespot PRs #1744 and #1745) is on librespot's `dev` branch,
  not in the 0.8.0 release on crates.io, so the plugin pins a git commit.

How it works when enabled:

- librespot logs in with device authorization (enter a code at spotify.com/pair)
  and appears as a Spotify Connect device named "Sintra". The owner can control
  playback from the Spotify app on a phone; audio goes to Discord.
- A custom librespot sink feeds PCM into a `songbird` raw input.
- Search uses the owner's own Spotify Web API app in Development Mode: `/search`
  returns at most 10 results per page, and recommendation and browse endpoints
  are not available to new apps.
- A Spotify Premium account is required.

Spotify's official headless client (Soloist, 2026) is a possible fallback that
does not depend on librespot; its licence is unknown, so it can only be an
external process.
