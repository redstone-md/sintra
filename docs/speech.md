# Local speech: `sintra-speech`

`sintra-speech` runs voice activity detection, speech recognition and speech
synthesis on the same machine as Sintra, a Raspberry Pi 4 by default. Nothing
is sent to a cloud speech service. It is a separate process (ADR 0003) that
`sintra` talks to over a Unix socket.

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

Synthesis: `Synthesize { id, locale, text }` is queued per connection and
spoken in order by a **Piper** voice, one sentence at a time, so the first
sentence is sent while the next is generated. `Speech` chunks carry at most one
second of mono 16-bit PCM at the voice's own rate (22050 Hz for the medium
voices) and end with `last: true`, also after `Cancel` or an error.

Text comes out in lower case without punctuation, as the grammars in
`sintra-voice` expect.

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
| `piper-ru-denis` | TTS | ru | 67 MB | 79 MB | MIT, CC0 data |
| `piper-ru-irina` | TTS | ru | 67 MB | 79 MB | MIT, data licence unknown |
| `piper-en-ljspeech` (default) | TTS | en | 67 MB | 80 MB | MIT, public-domain data |
| `piper-en-amy-low` | TTS | en | 67 MB | 79 MB | MIT, mimic3 data |

Most of each voice on disk is the espeak-ng data it phonemizes with.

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
version mismatch gets an `Error` and the connection closes. `Health` answers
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
