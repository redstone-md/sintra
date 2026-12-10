# Voice

The reference target is a Raspberry Pi 4 Model B with 4 GB of RAM. Speech
recognition and synthesis run on the Pi in `sintra-speech`
([speech.md](speech.md)); the LLM is remote. No cloud speech service is used.

## Local speech stack

| Stage | Model | Licence | Pi 4 evidence |
|---|---|---|---|
| VAD | Silero VAD | MIT | Under 1 ms per chunk (vendor figure) |
| STT, Russian | `sherpa-onnx-streaming-zipformer-small-ru-vosk-int8-2025-08-16` | Apache-2.0 | CV-ru WER 11.3 (self-reported); Pi 4 RTF not yet measured |
| STT, English | `sherpa-onnx-streaming-zipformer-en-20M` int8 | Apache-2.0 | RTF 0.038 on unnamed hardware; Pi 4 not yet measured |
| TTS | Piper medium via sherpa-onnx | GPL-3.0 (espeak-ng) | `en_US-lessac-medium` RTF 0.48 at 2 threads, 0.36 at 4 |
| Wake word | sherpa-onnx keyword spotting | Apache-2.0 | See below |

Ruled out on a Pi 4: Whisper tiny and base (slower than real time for Russian),
Kokoro (RTF 2.8 to 3.2 at 4 threads), MeloTTS and VITS (RTF above 2), and a
local LLM.

### Voices

| Language | Voice | Dataset licence |
|---|---|---|
| Russian | `ru_RU-dmitri-medium`, `ru_RU-denis-medium` | CC0 |
| Russian | `ru_RU-irina-medium` | Unknown (optional download) |
| Russian | `ru_RU-ruslan-medium` | CC BY-NC-SA (not in the catalog) |
| English | `en_US-ljspeech-medium` (default) | Public domain |
| English | `en_US-amy-low` | mimic3 voices (optional download) |

Russian Piper voices exist only in medium quality (63 MB each). Their Pi 4 RTF is
expected to match `en_US-lessac-medium`, which has the same size. The English
default is `en_US-ljspeech-medium`, whose dataset is in the public domain;
`lessac` was passed over for its dataset licence. Measured RTFs on an x86 host
are in [speech.md](speech.md#measurements).

## Speech port

Voice rooms talk to the speech engine through `SpeechPort` (`sintra-voice`):
they send `CoreToSpeech` messages and subscribe to `SpeechToCore` events from
`sintra-speech-protocol`. Every stream and synthesis id comes from
`sintra_voice::next_id`, so rooms sharing one engine never collide.

| Implementation | Use |
|---|---|
| `LoopbackSpeech` | No engine: logs streams and frame counts, answers each synthesis with a 200 ms tone |
| `SocketSpeech` | Client of `sintra-speech` at `[speech] socket` (relative to the config directory) or `[speech] tcp`; reconnects with backoff (0.5 s to 10 s) and reopens live streams after a reconnect |

Each Discord speaker gets a `SpeakerPipeline`: 48 kHz interleaved stereo is
averaged to mono, resampled to 16 kHz with `rubato` (`FftFixedInOut`, 960 in,
320 out) and cut into 20 ms frames of 320 samples by a `Framer`.

`VoiceRouter` turns a final transcript into a decision: ignore it, arm the
speaker after a bare name («Синтра…»), run a fast command, or start an agent
turn. Unaddressed speech is ignored unless the `open` mode is on.

### Wire format

Each message is a 4-byte big-endian length followed by the `postcard` body
(`sintra_speech_protocol::{read_frame, write_frame}`). The core opens with
`Hello { version, client }` and waits up to 5 s for
`Ready { version, server, stt, tts }`; a version mismatch closes the
connection. Audio frames sent while the socket lags are dropped, not queued.
A synthesis `Error` finishes that clause so the rest of the reply still
plays; synthesized audio is played at the `sample_rate` the engine reports.

## Wake word

No ready model for "Синтра" exists. Options, in order of preference:

1. **Addressed mode** (no training): the name is matched on the final
   transcript. The default `listen` turns on both `wake` and `addressed`, so
   this mode works while no wake model is installed. The recognizer is biased
   toward the name (`speech.name_boost`), and at the start of a phrase a word
   one letter off a name with the same first letter also counts ("синтера",
   "синтраф"; not "центра"). Works for Russian; the English model still
   loses a leading "Sintra" (see [speech.md](speech.md#the-assistants-name)).
2. **sherpa-onnx keyword spotting** with the keyword "sintra" spelled in
   English tokens. No training; whether it fires reliably for Russian speakers
   is measured in M0.
3. **A trained "Синтра / Sintra" model** (microWakeWord or openWakeWord) built
   from CC0 Russian Piper voices and English voices, published under a licence
   compatible with GPL. Planned for M4.

Ready-made models and why they are not the default:

| Model | Words | Licence | Use |
|---|---|---|---|
| microWakeWord v2 | okay nabu, hey jarvis, alexa, hey mycroft | Apache-2.0 | Can be bundled; English only; needs a TFLite runtime |
| openWakeWord | alexa, hey jarvis, hey mycroft, hey rhasspy | CC BY-NC-SA 4.0 | Optional user download only |
| microWakeWord "Ирина" (community) | Ирина | CC BY-NC-SA 4.0 | Optional user download only |
| Porcupine | any | Proprietary; free tier closed in June 2026 | Not usable |

## Latency budget, Pi 4

End of speech to first audio, estimates until M0 measures them:

| Stage | Fast path | LLM reply |
|---|---|---|
| End-of-turn silence (VAD) | 300-500 ms | 300-500 ms |
| Final transcript (streaming STT) | 50-150 ms | 50-150 ms |
| LLM time to first token | — | 200-800 ms |
| First clause synthesized (Piper, 2 threads) | 300-500 ms earcon or short phrase | 500-750 ms |
| Send to Discord | 60-100 ms | 60-100 ms |
| **Total** | **0.6-1.0 s** | **1.3-2.3 s** |

The upper end of the LLM column misses the 2.0 s target. Levers: speculative
start of the LLM request on a stable partial transcript, a shorter end-of-turn
hangover when the partial ends a clause, and providers with low time to first
token.

## CPU on four Cortex-A72 cores

- Silero VAD gates recognition: a silent speaker costs one small VAD run per
  32 ms. At most 2 streams decode at the same moment on a Pi 4
  (`Profile::max_local_stt_streams`); more concurrent speakers wait a few
  frames in their queue.
- Piper runs on 2 threads (`Profile::tts_threads`), leaving cores for STT and music.
- Music decode, resampling and Opus encode cost a few percent of one core per
  stream (estimate). Opus sources with 20 ms frames pass through without
  re-encoding when they are the only live track.
- Active cooling is required: sustained load throttles a passively cooled Pi 4.

## RAM on 4 GB (estimates)

| Component | RAM |
|---|---|
| Raspberry Pi OS Lite 64-bit | 200-300 MB |
| `sintra` | 80-150 MB |
| `sintra-speech` with ru and en STT and TTS loaded | 340-370 MB (measured on x86) |
| Music (yt-dlp and ffmpeg spikes, librespot) | 150-300 MB |
| **Peak** | **about 1.0-1.4 GB** |

## Discord voice pipeline

Code: `sintra-channels/src/infrastructure/discord/voice/`.

1. `VoiceHub` keeps one room per guild across adapter restarts. Songbird is
   set to decode received audio (`DecodeMode::Decode`, 48 kHz stereo).
2. `SpeakingStateUpdate` maps each SSRC to a Discord user id. A user is
   admitted once per room: listed in `acl.toml` (`InboundSink::knows`) means a
   speech stream is opened (`Open` with the person's locale and the wake
   word when `wake` listening is on); anyone else is ignored and logged by
   account.
3. Every 20 ms `VoiceTick` feeds each listed speaker's packet through their
   `SpeakerPipeline` and sends the 320-sample frames. Discord sends nothing
   while a person is quiet, so 1.2 s of silence frames follow their last
   packet for the engine's VAD to close the turn.
4. `Final` transcripts go through `VoiceRouter` with the speaker's armed
   state (wake word or bare name within 8 s). A fast command runs on the
   room if `acl.toml` gives a plain allow for its capability with the room
   size as audience; titles and "what's playing" are spoken back. Any other
   phrase becomes an `InboundEvent` with `Modality::Voice`, the voice channel
   as conversation and the room size as audience; its reply comes back
   through the adapter's `send` and is spoken.
5. Replies are cut into clauses (sentence ends, at least 24 characters, no
   Markdown), each sent as `Synthesize`; finished clauses play in order as
   16 kHz mono raw tracks. Music is ducked to 25 % while speech plays.
6. Barge-in: the person being answered talking for 160 ms (RMS above 1500),
   or the engine reporting `Activity { speaking: true }` on their stream,
   stops the speech and cancels queued clauses.

Music plays from the songbird queue: radio streams through `HttpRequest`,
everything else through songbird's yt-dlp input. Radio candidates are opened
in order with 6 s each until one plays, because directory entries are often
dead. Volume starts at 50 % (under the ceiling) and applies to every queued
track.

## Discord specifics

- Discord requires DAVE end-to-end encryption for voice since 1 March 2026.
  `songbird` 0.6.1 always advertises DAVE (`max_dave_protocol_version`) and
  uses `davey` to encrypt what the bot sends and decrypt each user's packets;
  there is no switch to turn on. A live channel test is still open. Stage
  channels are exempt from DAVE.
- Discord delivers each speaker as a separate stream, and the bot's own output is
  not in it, so no echo cancellation is needed.
