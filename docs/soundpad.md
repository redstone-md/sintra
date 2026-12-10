# Soundpad

Sintra keeps its own folder of short sounds (ba dum tss, sad trombone, bruh)
and plays them in Discord voice rooms. The agent plays them inside replies
(`[звук:бадум-тсс]`) or on request, people call them by voice or command,
and new ones come from the internet or from a file. No sound files ship with
Sintra; the starter pack is downloaded only when you ask for it.

Code: `crates/sintra-soundpad/` (index, matching, loudness, internet
sources), the tools in `crates/sintra-tools/src/builtin/sound/`, playback in
`crates/sintra-channels/src/infrastructure/discord/voice/room/sounds.rs`.

## Folder and index

The folder is `[voice] soundpad_dir`, by default
`$XDG_DATA_HOME/sintra/sounds` or `~/.local/share/sintra/sounds`. The older
key `sounds_dir` names the same folder. It holds the audio files (mp3, ogg,
opus, wav, flac, m4a) and `soundpad.toml`:

```toml
[[sound]]
id = "ba-dum-tss"
name = "ba dum tss"
aliases = ["бадум-тсс", "rimshot"]
tags = ["joke"]
file = "ba-dum-tss.mp3"
source = "myinstants"          # local, upload, myinstants, freesound, link
url = "https://www.myinstants.com/en/instant/ba-dumm-tss-7305/"
licence = "unknown: uploaded by a myinstants.com user"
attribution = "myinstants.com"
duration_ms = 3366             # after the length cap
loudness_db = -18.0            # measured before normalization
added = "2026-12-10T20:06:04Z"
```

A file copied into the folder by hand appears at the next start, or when the
dashboard page opens, named after the file. An entry whose file is gone is
dropped. Names are at most 60 characters, with at most 12 aliases and tags.

## Playback

Every sound is decoded by ffmpeg to mono 48 kHz, so songbird never
resamples it. Before playing it is:

- **Brought to one loudness**: -24 dBFS over its audible part, measured in
  100 ms blocks that skip silence (under -70 dBFS) and quiet tails (10 dB
  under the average), as EBU R128 gates. Synthesized speech averages about
  -21 dBFS, so a sound sits a little under the voice. A quiet recording is
  raised by at most 18 dB, and peaks stay under -3 dBFS.
- **Cut** at `[voice] soundpad_max_seconds` (10 s by default, 1-30) with an
  80 ms fade.

Decoded sounds are kept in memory after the first play.

## Finding a sound by name

`[звук:NAME]`, `sound.play`, `/sound` and the voice phrase all resolve NAME
against names and aliases the same way: case, `ё`/`е`, punctuation and
spaces do not matter, Cyrillic is compared in Latin transliteration too, and
small typos are forgiven (Jaro-Winkler). «бадумтсс», "badum-tss" and «Бадум
тсс» all find ba dum tss; «брух» finds bruh. Tags help `sound.search`, but
never make a sound play.

## Playing

| How | Example |
|---|---|
| In a reply, with `[voice] expressive_sounds` | `[звук:грустный тромбон]`, `[sound:vine boom]` ([voice.md](voice.md#expressive-speech)) |
| Voice, fast path | «Синтра, звук бадум-тсс», «включи звук брух», "play the sound vine boom" |
| Discord command | `/sound bruh`, `/sounds` |
| Agent tool | `sound.play {"name": "fanfare"}` |

A tag in a reply plays in the speech queue, between sentences. `/sound`, the
voice phrase and `sound.play` play over speech and music at once;
`sound.play {"over": false}` queues it after the current reply. Bare
«включи звук» stays unmute.

## From the internet

| Source | What | Status |
|---|---|---|
| [MyInstants](https://www.myinstants.com) | The largest meme soundboard. No API: Sintra reads the search page (`/en/search/?name=`) and instant pages (`og:audio`) and takes only mp3 files under `/media/sounds/`. User uploads with no stated licence | Works without a key |
| [Freesound](https://freesound.org/docs/api/) | API v2, Creative Commons sounds up to 15 s; Sintra stores the `preview-hq-mp3` with the licence and author | Needs a free API key in `FREESOUND_API_KEY` (environment or `sintra.secrets.toml`); skipped without one |
| A link | A sound page of either site, a direct audio file, or a video page cut through yt-dlp (`[music] ytdlp`) from `start_seconds` for the length cap | yt-dlp is needed only for video links |

Every download goes through the same guarded client as `web.fetch`: no
private, loopback or link-local addresses (checked again on each redirect),
5 MB at most, 25 s. A response that is HTML, an image or cannot be decoded is
refused and leaves no file. Searches fail soft: a source that is down or has
changed its page returns nothing and the others still answer. Pages and API
answers are untrusted data: only the title, the audio address and licence
fields are taken from them.

Check the licence before you play a sound to others. MyInstants states none;
Freesound sounds keep their CC licence and author in the index.

## Starter pack

```bash
sintra sounds seed
```

Downloads 14 meme sounds from MyInstants with Russian and English aliases
(ba dum tss, sad trombone, bruh, vine boom, air horn, crickets, laugh, sigh,
drumroll, fanfare, wow, applause, dun dun dun, emotional damage). Sounds
already present are kept. The dashboard's **Soundpad** page has the same
button. In this sandbox it added all 14 in 3.5 s.

## Commands, tools and API

```bash
sintra sounds list
sintra sounds search "sad trombone"
sintra sounds fetch --name "бадум-тсс" --alias rimshot "ba dum tss"
sintra sounds fetch --start 12 https://www.youtube.com/watch?v=...
```

Tools ([tools.md](tools.md#soundpad)): `sound.play`, `sound.list`,
`sound.search`, `sound.fetch`. The example `acl.toml` gives members play,
list and search; `sound.fetch` writes to the disk from the internet and
stays with the owner.

The dashboard page lists sounds with a preview, renames them, edits aliases
and tags, removes them, searches the internet and uploads files. Endpoints:
[api.md](api.md#soundpad).
