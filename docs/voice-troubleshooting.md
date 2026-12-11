# Troubleshooting voice receive

When the bot plays music but nobody is heard, follow the chain from the
engine to the transcript. Pipeline: [voice.md](voice.md#discord-voice-pipeline).

Run `sintra serve` with `SINTRA_LOG=info` for the lines below; with
`SINTRA_LOG=debug` (or `SINTRA_LOG=info,sintra_channels=debug,songbird=debug`)
the log also shows each admitted speaker, each transcript's text and
decision, and songbird's DAVE handshake. `stream_lib` (songbird's HLS reader)
is kept at `error` unless `SINTRA_LOG` names it.

| Line | Level | Meaning |
|---|---|---|
| `speech engine socket=… spawn=…` | INFO | Where the core looks for `sintra-speech`, and whether it starts the engine itself. It is started when the Discord adapter comes online, also when Discord is enabled later from the dashboard. |
| `sintra-speech started` / `sintra-speech exited` / `cannot start sintra-speech` | INFO / WARN | The supervised engine. An engine that exits at once usually lacks its models: see its own log lines above (`sintra-speech models`). |
| `speech engine ready` / `speech engine connected` | INFO | Handshake done; recognition works from here. |
| `speech engine is not connected: voice is not recognized` | WARN | Audio arrives for an engine that is down, once per outage, with the last connection error. |
| `joined a voice channel` | INFO | The room exists and listens. |
| `listening to a voice speaker` / `ignoring a voice speaker acl.toml does not list` | INFO | The first decoded packet of a person in this room; only listed accounts (`discord:<user id>`) are streamed. |
| `voice from an SSRC Discord never mapped to a user` | WARN | Decoded audio without the op 5 announcement; it cannot be attributed. Up to 2 s of it is held and given to the speaker if the announcement follows, otherwise it is not recognized. |
| `voice server changed; waiting for speakers to be announced again` | INFO | The voice connection moved to another server, which assigns SSRCs anew; `staled` mappings stop counting until Discord announces them again, so nobody's voice lands on someone else. |
| `an SSRC changed hands` | DEBUG | Discord announced an SSRC for a different person than before; their audio follows the new announcement. |
| `a voice phrase joined the waiting turn` | DEBUG | Someone spoke to Sintra while it was busy; the phrase is answered with the next turn. |
| `Discord announced a speaker but none of their audio was decrypted` | WARN | A speaker was announced and 10 s later nothing of theirs decrypted: the DAVE session or their decryptor is not ready (seen after a user joins mid-session). The room renews its voice connection (`voice connection renewed`), at most every 2 minutes and not again until some audio decoded after the last renewal. Announcements in the first 5 s of a connection are not watched, because Discord replays them for everyone present. |
| `voice transcript decision=… chars=…` | INFO | A final transcript and what it led to (`Ignore`, `Listen`, `Fast`, `Agent`; conversation cues such as «стоп» over a reply or «давай поболтаем» count as `Fast`); the text itself only at DEBUG. |
| `voice room summary` | INFO | Every 30 s when something happened: decoded packets, undecoded and unmapped packets, speakers admitted and ignored, frames sent and dropped, transcripts and decisions, the engine link (`connected`, `connecting`, `unreachable`, `loopback`) and seconds since the last transcript. |

Reading the summary: no summary at all while people talk means songbird
delivered no audio (DAVE dropping it, see the WARN above); `unmapped_packets`
means missing SSRC announcements; `speakers_ignored` means `acl.toml`;
`frames_dropped` or `engine=unreachable` means the engine; transcripts with
only `ignored` mean the name was not heard (check `[voice] names` and the
DEBUG text).

Several people: if Sintra mixes people up, check that each is listed in
`acl.toml` (`people[].name` gives a stable name), and look for `voice server
changed` or `an SSRC changed hands` around the confusion. If a reply stops
when others talk among themselves, they called it by name or said a stop
word; see [voice.md](voice.md#several-people-in-a-room).

## What the engine heard

When people are heard but the transcripts are wrong, record what reached the
engine and replay it stage by stage:

1. Set `[speech] capture_dir = "captures"` and restart. `sintra-speech serve`
   warns that it records, and writes the first two minutes of every voice
   stream to `captures/<unix time>-stream<id>.wav` when the stream closes:
   16 kHz mono, after Discord's Opus decoding, downmix and resampling, before
   the engine's gain control. It records everyone who speaks, so remove the
   setting and the files when done.
2. Run `sintra-speech diagnose --locale ru captures/` (a directory adds its
   WAV files; any WAV at any rate works, such as a phone recording). It loads
   the configured models and prints per file:

```text
models: zipformer-ru-small + gigaam-v3-ru; names: синтра, sintra

captures/1765440000-stream3.wav: 5.7 s, speech -46 dBFS, background -63 dBFS, peak -30 dBFS, clipped 0.00%
  ! very quiet speech: raise the microphone volume in Discord
  turn 1 at 0.00-3.80 s, confidence 1.00, final decode 987 ms
    streaming:   сбер численность населения тулуза
    second pass: сбер численность населения тулуза
```

`--json` prints one object per file (levels, problems, and per turn the start,
end, both texts, the decode time and whether a name was heard) for scripts.

Reading it:

| Symptom | Cause | What to do |
|---|---|---|
| `very quiet speech` or `quiet speech` | Discord input volume or the microphone is low. The gain control lifts speech by up to 24 dB, but below -45 dBFS words get lost | Raise the input volume in Discord; lower its input sensitivity threshold if it cuts word starts |
| `clipping` | The microphone or its boost overdrives | Lower the gain; clipped speech loses consonants |
| `noisy` | Less than 15 dB between speech and the background | Discord's noise suppression, a closer microphone |
| No turn, or fewer turns than phrases | The VAD heard no speech, or merged phrases with short pauses | Check the levels; pauses under `end_of_turn_ms` (700 ms) join phrases into one turn |
| One request split into two turns | Pauses longer than `end_of_turn_ms` | Raise `end_of_turn_ms` to 900-1000 |
| Streaming right, second pass wrong | The offline model misheard | Compare with `second_pass = false`; report the file |
| Text of another person in the room | A second talker or a TV close to the microphone | Push-to-talk or noise suppression in Discord |
| The name is missing from both texts | The name was not recognized | Add the spelling heard to `[voice] names`, or raise `name_boost` by one |
