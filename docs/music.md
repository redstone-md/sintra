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
| «громкость семь», «громкость 3» | A number is always percent: 7 %, 3 % |
| «громкость пять процентов», "volume 5%" | Set 5 % |
| «выключи звук», «включи звук» | Mute, unmute |
| «что играет», "what's playing" | Announce the current track |

Rules that keep titles and other requests intact:

- After a play verb the rest is a title unless it is only a volume phrase:
  "play louder than words" plays the song, «включи погромче» is +10 %.
- Source phrases count only at the end: "play video killed the radio star"
  and «включи радио гага» are titles.
- «включи свет», "turn on the lights" and other devices are left to the agent,
  and so are tasks: «поставь вотчер», «поставь будильник», «поставь лайк».
- A query is a name, not a sentence. A pronoun right after the verb
  («поставь себе …», «поставь мне …») or, in Russian, a personal pronoun or a
  conjunction anywhere in it («… я походил», «… потому что скучно») sends the
  phrase to the agent. A title such as «Я свободен» then takes the agent's
  `music.play` instead of the fast path.
- The name addresses Sintra at the start, when set off by commas
  («включи, Синтра, джаз»), or as the bare last word in the nominative
  («включи джаз синтра», but not «включи песню про синтру»).

`sintra parse "<phrase>"` shows how a phrase is understood.

The same grammar reads play requests typed in a Discord chat and addressed to
Sintra (a mention, a reply to the bot, its name, or any direct message):
«Синтра, включи 9 грамм тень» or "@Sintra play lofi" runs at once, without the
LLM, under the same `music.play` check as the tool. A link in the message is
kept exactly. Other phrases, and play requests the ACL refuses, go to the
agent.

## Requests run in the background

A play request answers at once: «Ищу «X», сейчас включу» or, behind other
tracks, its place in the queue. The search (radio directory, yt-dlp, the
Spotify page) runs in the background, two at a time per voice channel and at
most ten waiting. When it ends, the track plays or queues and a short notice
says so where the request came from: posted in the text channel it was typed
in, or spoken when the request was spoken. A failed search posts why.

- Requests keep their order: a search that ends early waits for the ones asked
  before it.
- `/queue` lists the tracks found, then the requests still searched.
- `/stopmusic` and leaving the channel cancel the searches.
- The same request from the same person within 10 s is answered "already
  searching" and added once; the same found track from the same person within
  10 s is queued once. An LLM retrying a slow call once queued one link dozens
  of times.
- A request naming nothing («включи музыку», "play something") is no search:
  it resumes paused music, names the current track, repeats the room's last
  request, or plays `[music] default_request`; otherwise Sintra asks what to
  play.

## Volume

The volume is a linear gain: 30 % plays samples at 0.3 of their level, and
what Sintra reports is what is applied. `voice.volume_ceiling` only caps the
level; it does not scale it. While Sintra speaks, music drops to a quarter of
the level (30 % plays at 0.075) and comes back when speech ends. A track
queued during speech takes the gain read under the same lock that restores it,
so it cannot stay ducked.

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

`GenreDictionary::classify` decides what a request is, from its words alone:

| Request | Kind | Sources, in order |
|---|---|---|
| «джаз», «рэп», "lofi", «классический рок» | Station (radio tag `jazz`, `hip hop`, `classic rock`) | Radio by tag, then a catalogue search for "`<tag>` mix" |
| «реп классика», "old school hip hop", «рэп 90-х» | Mix ("classic hip hop mix", "90s hip hop mix") | Catalogues |
| «9 грамм тень», "Artist - Title", anything quoted | Specific | Catalogues; the best title match of five |
| «музыку», "something" | Generic | See [above](#requests-run-in-the-background) |
| A link | Link | yt-dlp; Spotify links as below |

Synonyms share a tag: «реп», «рэп», «хип-хоп», "rap", "hip-hop" are `hip
hop`. Modifiers («классика» next to another genre, «олдскул», «старый»,
«хиты», «90-х», «нулевых», "classic", "old school", "hits", "90s") ask for an
age or popularity radio tags rarely carry, so a genre with one becomes a
catalogue search for a mix. A modifier alone is a station tag (`90s`,
`hits`); «классика» alone is classical music.

Catalogue sources (SoundCloud, YouTube) are tried in the order `[music]
sources` lists them. `MusicCatalog` stops at the first source that has
candidates; when every source fails, the first failure is reported. For a
specific track the five candidates are ranked by the share of query words in
the title, after folding case, ё and Cyrillic to Latin (`deunicode`), so «9
грамм тень» picks "9 Грамм — Тень" over "9 Gramm — Вдаль". Covers, remixes,
karaoke, bootleg and live versions lose half a point unless the query asks
for them, so an original beats a cover that repeats the artist's name; equal
scores keep the site's order.

Radio stations are fetched five per wanted result, ordered by votes, then
ranked: a stream that passed the directory's last check first, then a usual
bitrate (64-320 kbit/s), then votes and clicks on a log scale.

- `RadioBrowser` searches `/json/stations/search` on the public mirrors
  (`de1`, `fi1`, `de2`, `nl1`), 6 s per mirror, starting from the one that
  answered last. Genres search by tag, other text by station name, and an
  empty request («включи радио») takes the top stations. Only MP3 stations
  are listed, because songbird decodes MP3 without ffmpeg.
- `YtDlp` runs `yt-dlp --dump-json --flat-playlist -- ytsearch5:<query>`
  (`scsearch5:` for SoundCloud, the URL itself for links) with a 25 s limit.
  Without the program the error says to install yt-dlp; playback runs it
  again for the stream URL.
- Playback pipes `yt-dlp --quiet --no-progress --no-warnings` into `ffmpeg
  -hide_banner -nostats -loglevel error`. Their stderr is captured, not
  inherited: anything they write while the track is still wanted is logged
  once as a warning with its last lines; the broken pipes that follow a skip
  or stop are not.

## Spotify links

A Spotify link (`open.spotify.com/track/...`, `intl-xx/` paths, `spotify:`
URIs) is never streamed. `SpotifyPages` reads the public page's `og:title`
and `og:description` ("Rick Astley · Whenever You Need Somebody · Song ·
1987"), or Spotify's oEmbed endpoint when the page says nothing, and searches
the catalogues for "Artist - Title" as a specific track:

| Link | Search |
|---|---|
| Track | "Artist - Title" (the title alone through oEmbed) |
| Album | "Artist - Album", often a full-album upload |
| Artist | The name: one of their songs |
| Playlist, show, episode | Not supported: their tracks are not listed without Spotify's API |

A link Spotify does not know, such as one cut short, fails with "Spotify does
not know that link; check that it is complete".

## Spotify playback

Spotify playback is an opt-in plugin, off by default, because:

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
