# Recording

Sintra can record a Discord voice room and play the recording back, both
in the dashboard and into a voice room. Each source is kept on its own
layer, so one person can be listened to alone, and a mix of everything is
written beside the layers.

Code: `crates/sintra-recording/` (timeline, encoder, manifest, library),
the room taps in
`crates/sintra-channels/src/infrastructure/discord/voice/room/{recording,taps,replay}.rs`,
the tools in `crates/sintra-tools/src/builtin/recording/`, the endpoints in
`crates/sintra-gateway/src/presentation/http/recordings.rs` and the page in
`web/src/features/recordings/`.

## Layers and timeline

| Layer id | What it holds |
|---|---|
| `speaker-<discord user id>` | One person's decoded voice, labelled with their display name and `acl.toml` person id |
| `sintra` | Sintra's synthesized speech, cut where an interruption stopped it |
| `music` | Music and recordings played back, at the volume they played at, ducking included |
| `effects` | Soundpad sounds, tones and the listening chime |

All layers share one timeline that starts with the recording. Audio is
placed where it was heard: voice at the 20 ms tick songbird delivered it,
speech and sounds when they started playing, music as songbird read it.
Gaps are silence, so every file has the same length and the layers line up
sample for sample; a layer that starts late is padded from the start.
Small jitter (30 ms, 500 ms for music, which songbird reads in bursts) does
not open a gap. The mix is the sum of all layers, clipped to full scale.

Not recorded: radio stations, which reach songbird still encoded, and
speakers whose SSRC Discord never mapped to a user.

## Files

```
<dir>/<uuid v7>/
  manifest.json
  mix.opus  mix.peaks
  layers/speaker-123.opus  layers/speaker-123.peaks
  layers/sintra.opus  ...
```

Every `.opus` file is mono Ogg Opus at 48 kHz (64 kbit/s for the mix, music
and effects, 32 kbit/s for speech), encoded with libopus through `opus2`,
the binding songbird already links, in Ogg pages written by the `ogg`
crate. `.peaks` holds one byte per 100 ms with the loudest sample (0-255)
for the dashboard's waveforms.

`manifest.json`:

```json
{
  "version": 1,
  "id": "0193...",
  "status": "complete",
  "room": { "guild": "1", "channel": "2", "name": "General" },
  "started_by": "Alex",
  "started_at": "2026-12-11T18:00:00Z",
  "ended_at": "2026-12-11T18:12:31Z",
  "stop_reason": "requested",
  "sample_rate": 48000,
  "duration_ms": 751000,
  "peak_ms": 100,
  "mix": { "file": "mix.opus", "peaks": "mix.peaks", "bytes": 5120000 },
  "layers": [
    { "id": "speaker-123", "kind": "speaker", "label": "Alex", "user": "123",
      "person": "alex", "file": "layers/speaker-123.opus",
      "peaks": "layers/speaker-123.peaks", "bytes": 912000, "voiced_ms": 201000 }
  ],
  "markers": [{ "at_ms": 3500, "kind": "interruption", "layer": "speaker-123" }],
  "dropped_frames": 0
}
```

`status` is `recording`, `complete` or `interrupted`. `stop_reason` is
`requested`, `time_limit`, `size_limit`, `room_closed`, `crashed` or
`write_error`. Markers are `turn` (a speaker or Sintra starts after a
second of quiet) and `interruption` (a person starts while Sintra speaks).

## Writing and crashes

The recorder runs in its own thread. The voice side hands it audio without
waiting; a full queue (about 20 s of audio) drops frames and counts them in
`dropped_frames`. Frames are encoded 1.5 s behind real time, so memory
holds only that window plus a clip in flight. Each Ogg page holds one
second and is flushed when it closes; long silences reuse one encoded
silent packet. The manifest is rewritten every 5 seconds through a rename.

If the process dies, the files play up to their last page. At the next
start Sintra closes such recordings: the length is read from the mix's last
page, layers missing from the last manifest are found by their files, and
the status becomes `interrupted` with `stop_reason = "crashed"`.

## Limits and retention

`[recording]` in `sintra.toml` (see [configuration.md](configuration.md#recording)):
a recording stops by itself after `max_minutes`; finished recordings older
than `keep_days` are deleted at start and whenever a recording starts; when
the folder passes `max_total_mb` the oldest finished recordings go first,
and a running recording stops if it alone is over. A running recording is
never deleted.

## Consent

Recording people needs their notice. When a recording starts, Sintra:

- says in the room, in the language most people there set in `acl.toml`:
  «Внимание: этот разговор записывается. Чтобы остановить, скажите
  «Синтра, стоп запись».» / "Heads up: this conversation is being recorded.
  To stop it, say "Sintra, stop recording"."
- posts the same line with 🔴 in the voice channel's chat;
- puts 🔴 before its nickname in the guild (`nickname_indicator`, needs the
  Change Nickname permission; restored when the recording ends);
- tells everyone who joins while it runs, by voice and with a mention in
  the chat.

With `anyone_can_stop = true` (the default) anyone in the room may stop it,
by voice or `/record stop`, whatever `acl.toml` says. Voice reaches Sintra
only from people `acl.toml` lists; others use the command. Stopping and
limits are announced too. Transcripts and audio are never logged.

## Commands

| Where | Start | Stop | Other |
|---|---|---|---|
| Voice | «Синтра, начни запись», "Sintra, start recording" | «Синтра, стоп запись», «останови запись», "stop recording" | «проиграй последнюю запись» |
| Discord | `/record start` | `/record stop` | `/record list`, `/record play [n] [speaker]` |
| Agent tools | `recording.start` | `recording.stop` | `recording.list`, `recording.play` |
| Dashboard | Recordings page | Recordings page | play, download, delete |

Starting from Discord joins the caller's voice channel first. The ACL
capabilities are `recording.start`, `recording.stop`, `recording.list` and
`recording.play`; the example `acl.toml` grants them to the owner only.

## Playback

The dashboard's Recordings page plays a recording as a multitrack: one row
per layer with its waveform, mute, solo and volume, all layers kept in step
on one transport. Layers and the mix download as `.opus`. See
[dashboard.md](dashboard.md) and the endpoints in [api.md](api.md#recordings).

`recording.play`, `/record play` and the dashboard's "Play in room" queue the
mix or one layer in a voice room as a music track: ffmpeg decodes the file to
48 kHz raw PCM, the same path yt-dlp tracks take, so volume, pause, skip and
the queue apply. A queued recording survives a restart like any track.
