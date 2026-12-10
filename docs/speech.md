# Local speech: `sintra-speech`

`sintra-speech` runs voice activity detection, speech recognition and speech
synthesis on the same machine as Sintra, a Raspberry Pi 4 by default. By
default nothing is sent to a cloud speech service; the final transcript of each
utterance can opt in to NVIDIA's hosted Whisper
([Cloud final transcripts](#cloud-final-transcripts)). It is a separate process
(ADR 0003) that `sintra` talks to over a Unix socket.

## Quick start

```bash
sintra-speech --config sintra.toml models download   # about 290 MB, once
sintra-speech --config sintra.toml models verify
sintra-speech --config sintra.toml serve             # listens on speech.socket
```

Without `--config` (or `SINTRA_CONFIG`) it reads `sintra.toml` in the working
directory, and uses the `pi4` defaults when there is none. Logs follow
`SINTRA_LOG`, for example `SINTRA_LOG=info`.

Check a board before serving:

```bash
sintra-speech say --locale ru -o ru.wav "Синтра, включи джаз на радио."
sintra-speech transcribe --locale ru ru.wav          # VAD + STT, prints the RTF
sintra-speech probe --say "Привет!" ru.wav           # against a running server
```

## Pipeline

Per input stream (one per Discord speaker or device):

1. 16 kHz mono PCM arrives in 20 ms frames.
2. **Silero VAD** runs on every frame. A silent stream costs only this.
3. At speech onset the stream starts a **streaming zipformer** recognition,
   feeds it 0.5 s of silence (the encoder drops the first word without left
   context) and the last second of audio, so the first syllable is kept.
4. While the person speaks, `Partial` events carry the text so far.
5. After `end_of_turn_ms` of silence the VAD ends the turn: `Activity
   { speaking: false }`, then `Final` with the text, the language, start and
   end in ms since the stream opened, the decode time and a rough confidence.

Synthesis: `Synthesize { id, locale, text, voice, speed }` is queued per
connection and spoken in order by a **Piper** voice, one sentence at a time, so
the first sentence is sent while the next is generated. `voice` names a catalog
voice and `speed` a rate; both are optional ([Voices](#voices)). `Speech` chunks carry at most one
second of mono 16-bit PCM at the voice's own rate (22050 Hz for the medium
voices) and end with `last: true`, also after `Cancel` or an error.

Text comes out in lower case without punctuation. A cloud final has case and
punctuation; `sintra-voice` normalizes every transcript before its grammars and
addressing read it.

### The assistant's name

The small recognizers rarely saw "Синтра" in training and write "тинтера" or
"тимтера", so addressing by name failed. Each recognizer is biased toward the
names in its script (`[voice] names`, else "синтра" and "sintra") with
sherpa-onnx hotwords during beam search, `speech.name_boost` per token. The
models ship only `tokens.txt`, so a BPE vocabulary is derived from it into
`<models_dir>/.cache/` at start. On synthesized Russian commands (the
`piper-ru-dmitri` voice, fed through the Discord path):

| `name_boost` | Name heard in 5 commands | 5 phrases without the name |
|---|---|---|
| 0 | 1 | all correct |
| 5 (default) | 4 | all correct |
| 6 | 5 | one word changed ("какая" → "скай") |
| 7-8 | 5 | one phrase collapsed to "с" |

The English model gains nothing: it loses the first word of synthesized
English speech whatever the bias ("Sintra, play some jazz" → "y some jas").

## Cloud final transcripts

`speech.final_recognizer = "nvidia"` sends the audio of each finished utterance
to NVIDIA's hosted [Whisper large-v3](https://build.nvidia.com/openai/whisper-large-v3)
and uses its text as the `Final`. It is off by default (ADR 0009): with it on,
the voice of everyone Sintra hears leaves the machine.

What stays local: VAD, `Activity` and every `Partial`, so barge-in and
addressing do not wait for the network and work offline. What changes: the
`Final`, the text the assistant answers. The streaming model's final is the
fallback whenever the cloud fails.

**Set up.**

1. Sign in at [build.nvidia.com](https://build.nvidia.com) (a free NVIDIA
   developer account), open
   [openai/whisper-large-v3](https://build.nvidia.com/openai/whisper-large-v3)
   and press **Get API Key**. The key starts with `nvapi-`; the same key works
   for NVIDIA's hosted LLMs.
2. Store it as `NVIDIA_API_KEY`: in the dashboard under *Settings →
   Recognition*, or in the environment of `sintra-speech`, or in
   `sintra.secrets.toml` (`NVIDIA_API_KEY = "nvapi-..."`). The environment wins.
3. Try it before turning it on; this sends the file to NVIDIA and prints each
   text with its round trip:

   ```bash
   sintra-speech --config sintra.toml cloud --locale ru ru.wav
   ```

4. Set `final_recognizer = "nvidia"` in `[speech]` (or choose *NVIDIA Whisper*
   in the dashboard) and restart `sintra-speech` (`sintra serve` restarts its
   child when `sintra` restarts). The log says `final transcripts from NVIDIA
   Whisper` at start, or warns that the key is missing and stays local.

**How a call works.** `sintra-speech` keeps the utterance's audio (with the
pre-roll, at most 30 s) while it recognizes it locally. When the turn ends it
sends one Riva `Recognize` call over gRPC with TLS to `grpc.nvcf.nvidia.com:443`
with the headers `function-id: b702f636-f60c-4a3d-a6f4-f3568c13bd7d` (the
model) and `authorization: Bearer <key>`: 16 kHz mono `LINEAR_PCM`, language
`ru` or `en` from the stream, or `multi` with `speech.nvidia.language = "multi"`,
automatic punctuation on. The call runs on the async runtime, so the stream
keeps listening; one queue per stream keeps its finals in order. `decode_ms` in
the `Final` includes the round trip.

**Fallback.** The local final is used when there is no answer within
`speech.nvidia.timeout_ms` (2500 by default), on any error, when Whisper
returns nothing, or when it returns a subtitle credit it is known to invent
from noise («Продолжение следует», «Субтитры сделал DimaTorzok», "Thanks for
watching") that the local model did not hear. A breaker then skips the cloud
for a while instead of making every turn wait for the timeout: two failures in
a row, or one rate-limit answer, pause it for 15 s, doubling up to 10 min while
it keeps failing; a refused key pauses it for 10 min. One success closes it.
Utterances with an empty local final (noise) are not sent.

**Limits.** NVIDIA's trial tier allows up to 40 requests a minute and 10,000 a
day, shared by every utterance of every speaker; a busy voice channel can hit
it, and the breaker then keeps finals local. The trial terms ask not to upload
confidential information. NVIDIA offers the model only through gRPC (no
OpenAI-style `/audio/transcriptions` endpoint for it) and only offline
recognition, which is why partials stay local.

**Latency.** Measured against an in-process mock server (release build), the
client adds under 1 ms for 1-3 s utterances once the connection is open; the
first call pays the TLS and HTTP/2 handshake. The real round trip (network to
NVIDIA plus Whisper large-v3 inference) has not been measured yet; run
`sintra-speech cloud --repeat 5` with a key to see it on your link.

**Self-hosted Riva.** `speech.nvidia.endpoint = "http://host:50051"` points the
same client at a Riva or Whisper NIM server in the LAN (no function id, key
optional); `https://` uses TLS with the Mozilla root certificates.

The Riva protos are vendored from
[nvidia-riva/common](https://github.com/nvidia-riva/common) (MIT) in
`crates/sintra-riva/proto` and compiled at build time with a bundled `protoc`.

## Languages

Russian and English are loaded side by side (`speech.locales`); each costs one
recognizer and one voice. A stream uses:

1. the language given in `Open` (the speaker's profile), else
2. `speech.default_locale`.

`SetLocale` switches a stream from its next utterance, for example after the
speaker addressed Sintra in the other language in a text channel or the
transcript matched an English name spelling. The models cannot tell the
languages apart by sound, so running both recognizers on every turn would
double the CPU per speaker; on a `desktop` profile that is a possible later
option. Each `Final` says which model produced it.

## Models

All models come from the official
[k2-fsa/sherpa-onnx releases](https://github.com/k2-fsa/sherpa-onnx/releases);
their SHA-256 is pinned in `crates/sintra-speech/src/domain/catalog.rs`, and a
mismatch is refused. `models download` keeps only the files that are loaded
(test WAVs and fp32 duplicates are skipped) and writes a manifest with the hash
of every file, which `models verify` checks.

| Name | Kind | Language | Download | On disk | Licence |
|---|---|---|---|---|---|
| `silero-vad` | VAD | both | 0.6 MB | 0.6 MB | MIT |
| `zipformer-ru-small` (default) | STT | ru | 24 MB | 28 MB | Apache-2.0 |
| `zipformer-en-20m` (default) | STT | en | 128 MB | 42 MB | Apache-2.0 |
| `piper-ru-dmitri` (default) | TTS | ru | 67 MB | 79 MB | MIT, CC0 data |
| `piper-en-ljspeech` (default) | TTS | en | 67 MB | 80 MB | MIT, public-domain data |

Seventeen more voices are listed under [Voices](#voices). Most of each voice
on disk is the espeak-ng data it phonemizes with. Release archives ship no
models: `models download` fetches them once, and the dashboard's Voices tab
downloads single voices.

## Voices

`sintra-speech voices list` shows every voice, `*` for a language's configured
default and `!` for a dataset licence that forbids commercial use or does not
say. `sintra-speech models download piper-ru-irina` installs one, and
`say --voice piper-ru-irina --speed 1.2` tries it.

All voices are Piper VITS networks from the sherpa-onnx `tts-models` release,
downloaded and hashed for the catalog; the licence column is the dataset's,
from each `MODEL_CARD` (the networks are MIT). RTF is on 2 threads on the x86
host below, the best of three runs of the same sentence per language (the host
was shared with other builds, so single values vary by up to 2x). Every medium
voice has the same network, so on a Pi 4 (Cortex-A72, roughly four to six
times slower per core) expect an RTF of 0.25-0.5 on 2 threads, close to the
0.48 published for `lessac`; that is still faster than real time.

| Name | Speaker | Gender | Licence of the data | Gain | RTF x86 |
|---|---|---|---|---|---|
| `piper-ru-dmitri` (default) | Dmitri, RU | male | CC0 | +1.8 dB | 0.09 |
| `piper-ru-denis` | Denis, RU | male | CC0 | +0.4 dB | 0.06 |
| `piper-ru-irina` | Irina, RU | female | ! not stated | +4.7 dB | 0.07 |
| `piper-ru-ruslan` | Ruslan, RU | male | ! CC BY-NC-SA 4.0 | +5.2 dB | 0.06 |
| `piper-en-ljspeech` (default) | Linda, US | female | public domain | +3.0 dB | 0.06 |
| `piper-en-amy` | Amy, US | female | ! mimic3, not stated | +0.4 dB | 0.05 |
| `piper-en-amy-low` | Amy, US, 16 kHz | female | ! mimic3, not stated | +0.2 dB | 0.04 |
| `piper-en-kristin` | Kristin, US | female | public domain (LibriVox) | +2.0 dB | 0.06 |
| `piper-en-lessac` | Lessac, US | female | ! Blizzard 2013, research only | -1.9 dB | 0.06 |
| `piper-en-joe` | Joe, US | male | CC0 | +2.6 dB | 0.07 |
| `piper-en-john` | John, US | male | public domain (LibriVox) | +7.5 dB | 0.08 |
| `piper-en-norman` | Norman, US | male | public domain (LibriVox) | +4.1 dB | 0.13 |
| `piper-en-bryce` | Bryce, US | male | public domain | +2.3 dB | 0.06 |
| `piper-en-ryan` | Ryan, US | male | ! CC BY-NC-SA 4.0 | +0.6 dB | 0.05 |
| `piper-en-gb-alba` | Alba, GB | female | CC BY 4.0 | +4.0 dB | 0.06 |
| `piper-en-gb-cori` | Cori, GB | female | public domain (LibriVox) | +4.0 dB | 0.06 |
| `piper-en-gb-jenny` | Jenny, GB | female | ! own licence (Dioco) | +3.4 dB | 0.06 |
| `piper-en-gb-alan` | Alan, GB | male | ! mimic3, not stated | -2.8 dB | 0.05 |
| `piper-en-gb-northern-male` | Northern English, GB | male | CC BY-SA 4.0 | +0.1 dB | 0.05 |

Each download is 67 MB and takes 79-80 MB on disk. Irina is the only female
Russian Piper voice; there is no Russian multi-speaker model that runs on a
Pi (Kokoro has no Russian and an RTF near 3 there). The English multi-speaker
`en_US-libritts_r-medium` (904 unnamed speakers, CC BY 4.0, 82 MB) has the same
network and cost as the voices above; it is left out because choosing among
hundreds of numbered speakers is no choice for a person.

**Memory.** A loaded medium voice adds 90-100 MB to a running engine (measured
with `probe --voice` against `serve`: 382 MB warm with the two defaults, then
478, 580, 666, 741 and 839 MB after five more voices). A standalone `say`
process with one voice peaks at 180-250 MB, most of it ONNX Runtime. The
engine loads each language's default voice at start and other voices on first
use, and unloads the least recently used one when the loaded voices would pass
`speech.tts_memory_mb` (300 MB on `pi4`: three voices; 600 on `pi5`, 1200 on
`desktop`). A voice being spoken while it is unloaded finishes its request.

**Which voice speaks.** For each reply, the core asks for the voice the
answered person chose for that language, else the one chosen for the voice
room, else none, and the engine then uses `speech.tts` for the language. A
voice that is unknown, for another language or not installed is replaced by
the language's default with a warning naming the `models download` command,
so a reply is never lost. People choose by voice or text ([voice.md](voice.md#choosing-a-voice)).

**Loudness.** Voices differ by 10 dB as trained (-27.5 to -17.2 dBFS RMS of
speech). With `speech.tts_normalize` (default on) each voice's samples are
scaled by its catalog gain, measured to bring its speech to -20 dBFS; after
it the same sentences measure -20.5 to -18.7 dBFS. Peaks stay below 0 dBFS.

**Speed and pitch.** `speed` is passed to Piper as `length_scale = 1 / speed`,
0.5-2.0; `speech.tts_rate` is the default in percent. At 1.5 a 6.2 s Russian
sentence takes 4.6 s. Piper has no pitch control; shifting pitch would need a
resampler or vocoder pass per chunk, so it is not offered.

## Measurements

On a 4-core Intel Xeon at 2.3 GHz (x86 host, release build). Pi 4 numbers are
still to be taken; a Cortex-A72 core is roughly three to four times slower.

| Test | 1 thread | 4 threads |
|---|---|---|
| STT ru, 4.7 s synthesized phrase, VAD included | RTF 0.055 | RTF 0.12 |
| STT en, 6.5 s synthesized phrase | RTF 0.060 | RTF 0.091 |
| STT en, 16.7 s LibriSpeech test file | RTF 0.049 | — |
| TTS ru `piper-ru-dmitri`, 2 threads | RTF 0.10 | — |
| TTS en `piper-en-ljspeech`, 2 threads | RTF 0.09 | — |
| TTS, every voice, 2 threads | RTF 0.04-0.13 ([Voices](#voices)) | — |

More threads make these small models slower, so the profiles use one thread
per recognition stream and cap parallel decodes instead.

Three concurrent real-time English streams through `serve` used about 20% of
one core. Memory of `serve` with both languages loaded: 341 MB resident after
loading, 369 MB peak during the three streams, against a budget of 1 GB.

Round trip (TTS output fed back to STT): Russian "Синтра, включи, пожалуйста,
джаз на радио и сделай громкость потише. Какая завтра погода в Москве?" came
back as "тинтера включи пожалуйста джаст на радио сделай громкость потише какая
завтра погода в москве" (3 of 16 words wrong: the name, a loanword, a dropped
"и"). English synthesized speech loses or garbles the first word more often
("sintra please play some jazz" became "ra please play some jas"). Two
LibriSpeech files from the English model's test set (24 s, 64 words) came back
with two errors: the first word of one file and one rare word.

## Protocol

Messages are in `crates/sintra-speech-protocol`. Each is one frame: a 4-byte
big-endian length and the `postcard` encoding of `CoreToSpeech` or
`SpeechToCore`; frames over 1 MiB are refused. The client sends `Hello` with
`PROTOCOL_VERSION` and waits for `Ready`, which lists the loaded languages; a
version mismatch gets an `Error` and the connection closes. Version 2 added
`voice` and `speed` to `Synthesize`; postcard has no optional trailing fields,
so a version 1 core and a version 2 engine refuse each other at `Hello`.
`sintra` and `sintra-speech` ship together, so upgrade both. `Health` answers
with the open streams and uptime.

Backpressure: each stream queues two seconds of frames. When the speech
process falls behind, new frames are dropped and the core gets `Dropped` with
the count, because late audio is worth less than current audio and blocking
the socket would stall the other speakers. Outgoing messages share one bounded
queue per connection, so a core that stops reading slows the workers rather
than growing memory. At most 16 streams are open per connection.

The Unix socket is created with mode 0600. TCP (`speech.tcp`) is unencrypted:
use it only inside a trusted LAN.

## Native libraries

`sherpa-onnx` 1.13.8 is linked as shared libraries: `libsherpa-onnx-c-api.so`
(with espeak-ng inside) and `libonnxruntime.so`, prebuilt by k2-fsa for glibc
2.17 and later. The build script of `sherpa-onnx-sys` downloads the archive for
the target from the sherpa-onnx release and copies the libraries next to the
binary; `crates/sintra-speech/build.rs` sets the rpath to `$ORIGIN`, so the
binary finds them in its own directory without `LD_LIBRARY_PATH`. Keep the
three files together.

Offline builds: put the archive (for example
`sherpa-onnx-v1.13.8-linux-aarch64-shared-cpu-lib.tar.bz2`) in a directory and
set `SHERPA_ONNX_ARCHIVE_DIR` to it, or point `SHERPA_ONNX_LIB_DIR` at the
unpacked `lib/`.

Cross-compiling for the Pi:

```bash
cargo zigbuild --release -p sintra-speech --target aarch64-unknown-linux-gnu.2.31
ls target/aarch64-unknown-linux-gnu/release/
# sintra-speech  libsherpa-onnx-c-api.so  libonnxruntime.so
```

Sizes for aarch64: `sintra-speech` 4.7 MB, `libsherpa-onnx-c-api.so` 4.6 MB,
`libonnxruntime.so` 34.6 MB. The binary needs glibc 2.30 and the libraries
`libstdc++.so.6` (GLIBCXX 3.4.19); Raspberry Pi OS 11 and 12 have both. Release
archives ship all three files (see `.github/workflows/release.yml`).

Why 1.13.8 and not 2.x: [ADR 0008](adr/0008-sherpa-onnx-1-13-shared-libraries.md).
