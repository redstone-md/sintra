# Local speech: `sintra-speech`

`sintra-speech` runs voice activity detection, speech recognition and speech
synthesis on the same machine as Sintra, a Raspberry Pi 4 by default, or a
desktop or server with larger models ([Profiles](#profiles)). By default
nothing is sent to a cloud speech service; the final transcript of each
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
directory, and uses the defaults with the profile detected (`auto`) when there
is none. Logs follow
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
2. **Gain control** lifts quiet speech toward -22 dBFS (at most +24 dB) and
   never lifts the background above -50 dBFS. A Discord user with a low
   microphone arrives near -45 dBFS, where the VAD missed one phrase in four.
   The gain falls fast on loud input and rises back slowly (6 dB in 20 s), so a
   television or a second talker in the room is not raised to speech level
   once the speaker stops.
3. **Silero VAD** runs on every frame. A silent stream costs only this.
4. At speech onset the stream starts a **streaming zipformer** recognition,
   feeds it 0.5 s of silence (the encoder drops the first word without left
   context) and the last second of audio, so the first syllable is kept. The
   pre-roll never reaches back into the previous turn, whose last word would
   otherwise start the next transcript.
5. While the person speaks, `Partial` events carry the text so far.
6. After `end_of_turn_ms` of silence (700 ms by default) the VAD ends the turn: `Activity
   { speaking: false }`, then `Final` with the text, the language, start and
   end in ms since the stream opened, the decode time and a rough confidence.
   When the partial text ends on a word that cannot end a request ("и",
   "чтобы", "потому что", "and", "the", "to", "um") the turn is held open
   500 ms longer, so "включи музыку и... сделай погромче" stays one request.
   The hold fits inside the 700 ms of silence the Discord room sends after
   the last packet.
7. With a [second pass](#second-pass) (`desktop` and `server`), the turn's
   audio is decoded again by an offline model and that text is the `Final`;
   the streaming text is the fallback, also when the second pass returns
   nothing for speech the streaming model heard (two words or more).

Synthesis: `Synthesize { id, locale, text, voice, speed }` is queued per
connection and spoken in order by a **Piper** or **Supertonic** voice, one sentence at a time, so
the first sentence is sent while the next is generated. `voice` names a catalog
voice and `speed` a rate; both are optional ([Voices](#voices)). `Speech` chunks carry at most one
second of mono 16-bit PCM at the voice's own rate (22050 Hz for Piper
voices, 44100 Hz for Supertonic) and end with `last: true`, also after
`Cancel` or an error.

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
The second pass fixes both: its models are biased toward the same names (a
character vocabulary for GigaAM, a derived BPE vocabulary for Parakeet, both
the capitalized and lower-case spelling for cased models) and hear the name
in 27-29 of 32 Russian and 57-62 of 64 English commands
([Second pass](#second-pass)).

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

## Profiles

`profile` in `sintra.toml` sizes the engine and picks the default models;
any model can still be named per language in `[speech]`
([configuration.md](configuration.md#profile)).

| | `pi4` | `pi5` | `desktop` | `server` |
|---|---|---|---|---|
| Parallel decodes | 2 | 4 | 8 | 16 |
| STT threads per stream and second pass | 1 | 1 | 2 | 2 |
| TTS threads | 2 | 3 | 4 | 4 |
| `tts_memory_mb` | 300 | 600 | 1500 | 4000 |
| Streaming STT ru | `zipformer-ru-small` | same | same | same |
| Streaming STT en | `zipformer-en-20m` | same | same | `zipformer-en-large` |
| Second pass | off | off | on | on |
| Second pass ru | (`gigaam-v3-ru`) | (same) | `gigaam-v3-ru` | `gigaam-v3-ru` |
| Second pass en | (`parakeet-tdt-110m-en`) | (same) | `parakeet-tdt-110m-en` | `parakeet-tdt-0.6b-v3` |
| Voice ru | `piper-ru-denis` | same | same | `supertonic-ru-f3` |
| Voice en | `piper-en-kristin` | same | same | `supertonic-en-f1` |
| Download with both languages | 287 MB | 287 MB | 562 MB | 1.12 GB |

`profile = "auto"`, the default, picks one of these at start and logs it at
INFO: a Raspberry Pi gets `pi4` or `pi5`, 8 or more threads with 16 GB `server`,
4 or more threads with 8 GB `desktop`, anything smaller `pi4`. The default used
to be `pi4`, so a desktop without a `profile` line ran the small models
without a second pass, which more than doubles the word error rate on English. With
`second_pass = true` a Pi profile uses the models in brackets; on a Pi 4
GigaAM's RTF would be around 0.3-0.5, which delays every final transcript by
about a second.

`sintra-speech models download` without names fetches what the configured
profile uses, second pass included.

## Second pass

The streaming recognizers give partial text within tens of milliseconds, but
their final text is weak, the name worst of all. With a second pass the engine
keeps each utterance's audio (up to 30 s) and decodes it again with an
offline NeMo transducer when the turn ends; that text is the `Final`. On an
error, or a longer turn, the streaming final is used. Partials still come
from the streaming model, so barge-in and the follow-up window react as
before. ADR 0010 records the choice.

With `final_recognizer = "nvidia"` the cloud final replaces the second-pass
text, and the second-pass text becomes its fallback.

Offline models write case and punctuation ("Okay Sintra, what's the weather
tomorrow?"); the engine lower-cases and strips punctuation like the streaming
models' output. Parakeet writes numbers as digits ("30%"), GigaAM as words.

**Candidates.** Every model the sherpa-onnx 1.13.8 `asr-models` release offers
for Russian or English that could beat the defaults, measured with the same
harness: 22 Russian and 22 English synthesized commands, 4 Russian Piper
voices and 8 English ones, each clean and with white noise at 12 dB SNR, plus
three LibriSpeech clips. "Name" counts commands whose transcript contains
«синтра» or "sintra"; no model inserted the name into the six phrases without
it («встретимся в центре города», "meet me at the central station"). Two ONNX
threads, 4-core Xeon at 2.1 GHz; "final" is the decode time after the end of
the audio.

| Model | Lang | WER clean / noisy / LibriSpeech | Name clean / noisy | Final p50 | RTF | RSS | Licence |
|---|---|---|---|---|---|---|---|
| `zipformer-ru-small`, streaming, boost 5 | ru | 16.5% / 21.0% | 23/32, 21/32 | 0-22 ms | 0.04 | 76 MB | Apache-2.0 |
| T-one, streaming CTC, no hotwords | ru | 40.5% / 46.6% | 9/32, 7/32 | 41 ms | 0.16 | 520 MB | Apache-2.0 |
| zipformer ru 2024-09-18, offline, boost 1.5 | ru | 14.2% / 20.3% | 18/32, 11/32 | 53 ms | 0.02 | 116 MB | Apache-2.0 |
| GigaAM v2 RNNT, boost 1.5 | ru | 6.1% / 7.4% | 26/32, 28/32 | 381 ms | 0.15 | 294 MB | MIT |
| GigaAM v3 CTC, no hotwords | ru | 11.5% / 19.6% | 16/32, 10/32 | 170 ms | 0.07 | 290 MB | MIT |
| **GigaAM v3 RNNT, boost 1.0** (`gigaam-v3-ru`) | ru | **1.5% / 5.5%** | **29/32, 27/32** | 220 ms | 0.09 | 285 MB | MIT |
| Parakeet TDT 0.6B v3, boost 1.5 | ru | 10.1% / 18.9% | 24/32, 22/32 | 313 ms | 0.12 | 782 MB | CC-BY-4.0 |
| `zipformer-en-20m`, streaming, boost 5 | en | 41.5% / 44.9% / 5.2% | 0/64, 0/64 | 10 ms | 0.04 | 83 MB | Apache-2.0 |
| zipformer en 2023-06-26, streaming (`zipformer-en-large`) | en | 43.4% / 41.3% / 0.0% | 0/64, 0/64 | 22 ms | 0.08 | 128 MB | Apache-2.0 |
| **Parakeet TDT 110M, boost 2.0** (`parakeet-tdt-110m-en`) | en | 9.2% / 9.2% / 2.6% | 58/64, 60/64 | 106 ms | 0.04 | 190 MB | CC-BY-4.0 |
| Parakeet TDT 0.6B v2, boost 2.5 | en | 9.7% / 12.3% / 2.6% | 61/64, 59/64 | 303 ms | 0.12 | 767 MB | CC-BY-4.0 |
| **Parakeet TDT 0.6B v3, boost 2.5** (`parakeet-tdt-0.6b-v3`) | en | **5.3% / 4.6%** / 2.6% | 59/64, 57/64 | 311 ms | 0.12 | 782 MB | CC-BY-4.0 |

- GigaAM v3's character vocabulary needs a small boost: at 2.5 its name hits
  fall to 13/32 and at 3.5 to 4/32, with glued forms like «синтрасинтра».
  The catalog stores the tuned boost per model; `name_boost` scales it.
- Both English streaming models drop the leading name of synthesized speech
  whatever the bias; the larger one is better on real speech (0% against 5.2%
  on LibriSpeech), so `server` uses it for steadier partials.
- Four threads per decode were slower than two on the 4-core host (GigaAM 322
  against 220 ms). On a 6-core Ryzen, two threads per decode leave room for
  three decodes at once.
- A Ryzen 5 3600X at 4.4 GHz is about 2-2.5 times faster per core than the
  test host: expect the second pass to add 90-110 ms (GigaAM) and 120-160 ms
  (Parakeet 0.6B) after the end of a short command.
- Whisper was not measured: its decoder runs once per output token, which on
  a CPU costs more than a transducer with an encoder of the same size, and
  Parakeet already reaches 2.6% on the LibriSpeech clips (one word in 38).

## Models

Models come from the official
[k2-fsa/sherpa-onnx releases](https://github.com/k2-fsa/sherpa-onnx/releases),
the Vosk voices from [alphacephei.com](https://alphacephei.com/vosk/models)
and the stress models from the `ruaccent/accentuator` Hugging Face repository
at a pinned revision; their SHA-256 is pinned in
`crates/sintra-speech-protocol/src/domain/catalog/` (per file for the stress
models), and a mismatch is refused. `models download` keeps only the files that are loaded
(test WAVs, export scripts and fp32 duplicates are skipped) and writes a manifest with the hash
of every file, which `models verify` checks.

| Name | Kind | Language | Download | Licence | Profiles |
|---|---|---|---|---|---|
| `silero-vad` | VAD | both | 0.6 MB | MIT | all |
| `zipformer-ru-small` | STT | ru | 24 MB | Apache-2.0 | all |
| `zipformer-en-20m` | STT | en | 128 MB | Apache-2.0 | `pi4`, `pi5`, `desktop` |
| `zipformer-en-large` | STT | en | 310 MB | Apache-2.0 | `server` |
| `gigaam-v3-ru` | second pass | ru | 167 MB | MIT | `desktop`, `server` |
| `parakeet-tdt-110m-en` | second pass | en | 108 MB | CC-BY-4.0 | `desktop` |
| `parakeet-tdt-0.6b-v3` | second pass | en | 487 MB | CC-BY-4.0 | `server` |
| `ruaccent-tiny` | stress and ё | ru | 28 MB | MIT | all, with `tts_stress` |
| `vosk-ru-m1` | TTS | ru | 135 MB, shared by 5 voices | Apache-2.0 | `desktop` |
| `piper-ru-denis` | TTS | ru | 67 MB | MIT, CC0 data | `pi4`, `pi5` |
| `piper-en-kristin` | TTS | en | 67 MB | MIT, public-domain data | `pi4`, `pi5`, `desktop` |
| `supertonic-ru-f3`, `supertonic-en-f1` | TTS | both | 129 MB, shared | OpenRAIL-M | `server` |

CC-BY-4.0 asks for attribution of NVIDIA's Parakeet models where they are
redistributed; Sintra downloads them from the sherpa-onnx release and ships
none. Forty-two more voices are listed under [Voices](#voices). Most of a
Piper voice on disk is the espeak-ng data it phonemizes with. Release archives
ship no models: `models download` fetches them once, and the dashboard's
Voices tab downloads single voices.

## Voices

`sintra-speech voices list` shows every voice, `*` for a language's configured
default and `!` for a dataset licence that forbids commercial use or does not
say. `sintra-speech models download piper-ru-irina` installs one, and
`say --voice piper-ru-irina --speed 1.2` tries it.

The voices below are Piper VITS networks from the sherpa-onnx `tts-models` release,
downloaded and hashed for the catalog; the licence column is the dataset's,
from each `MODEL_CARD` (the networks are MIT). RTF is on 2 threads on the x86
host below, the best of three runs of the same sentence per language (the host
was shared with other builds, so single values vary by up to 2x). Every medium
voice has the same network, so on a Pi 4 (Cortex-A72, roughly four to six
times slower per core) expect an RTF of 0.25-0.5 on 2 threads, close to the
0.48 published for `lessac`; that is still faster than real time.

| Name | Speaker | Gender | Licence of the data | Gain | RTF x86 |
|---|---|---|---|---|---|
| `piper-ru-denis` (default) | Denis, RU | male | CC0 | +0.4 dB | 0.06 |
| `piper-ru-dmitri` | Dmitri, RU | male | CC0 | +1.8 dB | 0.09 |
| `piper-ru-irina` | Irina, RU | female | ! not stated | +4.7 dB | 0.07 |
| `piper-ru-ruslan` | Ruslan, RU | male | ! CC BY-NC-SA 4.0 | +5.2 dB | 0.06 |
| `piper-en-ljspeech` | Linda, US | female | public domain | +3.0 dB | 0.06 |
| `piper-en-amy` | Amy, US | female | ! mimic3, not stated | +0.4 dB | 0.05 |
| `piper-en-kristin` (default) | Kristin, US | female | public domain (LibriVox) | +2.0 dB | 0.06 |
| `piper-en-lessac` | Lessac, US | female | ! Blizzard 2013, research only | -1.9 dB | 0.06 |
| `piper-en-joe` | Joe, US | male | CC0 | +2.6 dB | 0.07 |
| `piper-en-john` | John, US | male | public domain (LibriVox) | +7.5 dB | 0.08 |
| `piper-en-bryce` | Bryce, US | male | public domain | +2.3 dB | 0.06 |
| `piper-en-ryan` | Ryan, US | male | ! CC BY-NC-SA 4.0 | +0.6 dB | 0.05 |
| `piper-en-hfc-female` | Hi-Fi-CAPTAIN female, US | female | ! CC BY-NC-SA 4.0 | +4.5 dB | 0.06 |
| `piper-en-hfc-male` | Hi-Fi-CAPTAIN male, US | male | ! CC BY-NC-SA 4.0 | +6.0 dB | 0.06 |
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

### Vosk voices

`vosk-model-tts-ru-0.7-multi` (Alpha Cephei, Apache-2.0) is a VITS network
with five Russian speakers at 22.05 kHz. It phonemizes with its own
dictionary and letter rules, which read `+` before a stressed vowel, so it is
the one family that takes the [front-end's](#russian-text-front-end) stress;
it also raises the pitch at the end of a question (+1.6 semitones over the
utterance's median against -2.2 to -2.7 for the same sentence with a full
stop), where Piper and Supertonic end both alike. The engine runs it through
ONNX Runtime with `ort` (ADR 0012). One 135 MB download and one loaded
network serve all five speakers; loading takes about 3.5 s on the x86 test
host (network 2.4 s, dictionary 0.9 s) and adds about 180 MB, 80 MB more than
a Piper voice. RTF is 0.095 on 2 threads against 0.075 for Piper `medium`.

| Name | Gender | UTMOS | Round trip | Gain | Speech rate |
|---|---|---|---|---|---|
| `vosk-ru-m1` (`desktop` default) | male | 3.18-3.45 | 0-2.4% | +1.9 dB | 6.4 syllables/s |
| `vosk-ru-m2` | male | 3.22-3.27 | 0-1.2% | +1.5 dB | 6.5 |
| `vosk-ru-f3` | female | 3.30-3.45 | 0-1.2% | +0.5 dB | 5.6 |
| `vosk-ru-f1` | female | 3.29-3.32 | 0-1.2% | +1.5 dB | 5.4, long pauses |
| `vosk-ru-f2` | female | 3.01-3.05 | 0% | +0.9 dB | 6.4 |

Scores are from the eight sentences of the [front-end
measurements](#russian-text-front-end), two renderings each. Vosk 0.9 was
not added: its 626 MB ruBERT encoder makes it 3-4 times slower and it scored
2.4-3.2. The single-speaker 0.4 models (`irina`, `natasha`) duplicate these
speakers; 0.1 `tamara` uses an older dictionary format.

### High-quality voices (`desktop`, `server`)

For a machine with fast cores the catalog adds Supertonic 3 and three Piper
`high` voices. Supertonic 3 (Supertone, 2026) is a flow-matching model with
ten speakers (F1-F5, M1-M5) for 31 languages, Russian and English among them,
at 44.1 kHz; it reads text with its own frontend, so it needs no espeak-ng and
runs in sherpa-onnx 1.13.8 (ADR 0008 stays). Each speaker is a catalog entry
per language (`supertonic-ru-f1` … `supertonic-en-m5`), all one 129 MB
download that one loaded model serves. The engine synthesizes Supertonic
sentence by sentence with 8 flow steps (4 left audible artifacts, see
[Voice audit](#voice-audit)). Its weights are under OpenRAIL-M:
commercial use is allowed, but the licence lists forbidden uses that pass on
to anyone given the model. Piper `high` voices use a network four to five
times larger than `medium` at the same 22.05 kHz.

| Name | Speaker | Gender | Licence | Gain |
|---|---|---|---|---|
| `supertonic-ru-m1` … `-m5` | Supertonic M1-M5, RU | male | OpenRAIL-M | +1.3 to +3.0 dB |
| `supertonic-ru-f3` (`server` default), `-f1` … `-f5` | Supertonic F1-F5, RU | female | OpenRAIL-M | +2.4 to +3.0 dB |
| `supertonic-en-f1` (`server` default) … `-f5` | Supertonic F1-F5, US | female | OpenRAIL-M | +2.3 to +3.5 dB |
| `supertonic-en-m1` … `-m5` | Supertonic M1-M5, US | male | OpenRAIL-M | +1.8 to +3.3 dB |
| `piper-en-libritts-high` | LibriTTS speaker 0, US | female | CC BY 4.0 | +2.5 dB |
| `piper-en-ryan-high` | Ryan (high), US | male | ! CC BY-NC-SA 4.0 | -3.8 dB |
| `piper-en-lessac-high` | Lessac (high), US | female | ! Blizzard 2013, research only | -4.2 dB |

There is no Russian Piper `high` voice. Piper gains were measured like the
ones above, on the preview sentence; Supertonic gains on the five audit
sentences at 8 steps.

**TTS candidates.** First audio is the time from a request to the first
sentence's samples, measured per sentence over seven Russian or English
sentences of a typical reply (1-10 words each), 4 threads on the 4-core
test host; the Ryzen column divides by 2-2.5. Round trip is the WER of the
synthesized sentences transcribed by the second-pass models, a measure of
intelligibility rather than naturalness.

| Model | Rate | RTF | First audio p50 / max | Ryzen p50 / max (est.) | Round trip ru / en | RSS |
|---|---|---|---|---|---|---|
| Piper `medium` (dmitri, lessac) | 22.05 kHz | 0.05 | 77 / 148 ms | 35 / 70 ms | 5.7% / 2.0% | 92 MB |
| Piper `high` (ryan) | 22.05 kHz | 0.19 | 297 / 691 ms | 120-150 / 280-350 ms | — / 2.0% | 156 MB |
| Supertonic 3, 3 steps | 44.1 kHz | 0.16-0.17 | 438-481 / 633-715 ms | 175-240 / 255-360 ms | | 190 MB |
| Supertonic 3, 4 steps | 44.1 kHz | 0.18-0.20 | 501-520 / 629-813 ms | 200-260 / 250-410 ms | 0.0-5.7% / 4.0-6.0% | 190 MB |
| Supertonic 3, 5 steps | 44.1 kHz | 0.23-0.24 | 615-655 / 877-1015 ms | 245-330 / 350-510 ms | | 190 MB |
| **Supertonic 3, 8 steps** | 44.1 kHz | 0.30-0.35 | about 850 ms (est.) | **about 350-450 ms** (est.) | 6.4-8.5% / 6.7-13.3% | 190 MB |
| Kokoro v1.0 (fp32), en only | 24 kHz | 0.32 | 649 / 1277 ms | 260-325 / 510-640 ms | — / 0.0% | 414 MB |
| Kokoro v1.0 int8, en only | 24 kHz | 1.16 | — | — | — | 218 MB |

Supertonic with 8 steps is the `server` default: the only higher-quality
Russian option, at 44.1 kHz. The first sentence costs about 150 ms more than
at 4 steps (8-step values are scaled from the measured RTF on a loaded
host); 4 steps sounded unfinished in the [audit](#voice-audit).
Kokoro has no Russian, its first audio is over budget and it would need its
own lexicon frontend, so it is not in the catalog. Silero TTS (Russian,
CC BY-NC-SA) does not run in sherpa-onnx. Matcha-TTS and Kitten in sherpa-onnx
have no Russian model either.

### Voice audit

Every catalog voice and nine candidates read the same five sentences per
language (a greeting, weather with numbers, a playlist with an English band
name, a timer, a date and a street address) through `sintra-speech say`, so
the gain, trimming and limiter below are included. Scores:

- **UTMOS** (UTMOS22 strong, a predictor of the mean opinion score, 1-5). It
  was trained on English, so Russian values only rank Russian voices among
  themselves.
- **Round trip**: word error rate of the audio transcribed by the `server`
  second pass (GigaAM v3, Parakeet 0.6B v3). The English text has a floor near
  12% from words every voice loses the same way ("Daft Punk",
  "twenty-five"), so differences matter more than the level.
- Speech loudness, peak, clipped samples and the longest pause.

| Voice | UTMOS | Round trip | Note |
|---|---|---|---|
| `supertonic-ru-f3` (default) | 3.76 | 8.5% | best Russian; was 2.7 at 4 steps |
| `supertonic-ru-f1`, `-m1`, `-f5`, `-m4`, `-m5` | 3.52-3.65 | 6.4% | |
| `piper-ru-irina` | 3.16 | 6.4% | ! licence not stated |
| `piper-ru-denis` (Pi default) | 2.62 | 6.4% | best commercial-use Piper voice |
| `piper-ru-dmitri` | 2.25 | 12.8% | the old default; heard as «включай», «напомни», «цверской» |
| `supertonic-en-f1` (default) … `-f4`, `-m4` | 4.39-4.47 | 10-12% | |
| `piper-en-kristin` (Pi default) | 4.39 | 3.3% | clearest English Piper voice |
| `piper-en-hfc-female`, `-male` (new) | 4.46, 4.30 | 13.3%, 11.7% | ! non-commercial data |
| `piper-en-ljspeech` | 3.83 | 3.3% | the old default |

At 4 flow steps Supertonic scored 1.8-2.7 in Russian and 2.7-3.8 in English,
with audible noise, 1.2 s gaps between sentences and clipped peaks; 8 steps
lift it to 3.1-3.8 and 3.9-4.5. The engine now trims each synthesized chunk to
80 ms of silence before the speech and 250 ms after it, and a soft limiter
keeps peaks under -0.2 dBFS. After it no voice clips, and the speech of every
voice measures -18.6 to -23.4 dBFS.

Removed, with the reason:

| Voice | UTMOS | Round trip | Why |
|---|---|---|---|
| `piper-en-amy-low` | 4.29-4.46 | 11.7% | the 16 kHz copy of `piper-en-amy`, so nothing above 8 kHz; UTMOS listens at 16 kHz and cannot hear the loss |
| `piper-en-norman` | 3.42 | 6.7-8.3% | the lowest English score, and the slowest medium voice (RTF 0.13) |
| `piper-en-ljspeech-high` | 3.75-3.88 | 15% | no better than the medium `ljspeech` (3.78-4.04, 3.3-8.3%) at four times the cost |
| `piper-en-gb-cori-high` | 3.75-4.15 | 8.3-10% | mixed against the medium `cori` (3.68-3.83, 3.3-6.7%) at four times the cost |

Ranges are over the renderings before and after trimming and, for the
voices that stayed, the final listening pack.

A configured removed voice is replaced by the profile's default with a
warning at start, and a person's or room's choice of one falls back the same
way. Candidates not added: Kokoro v1.0 (`af_heart` 4.48, Apache-2.0), equal to
Supertonic at 8 steps but without Russian and slower; Piper `sam` (4.16,
Apache-2.0; a non-binary voice the catalog's gender field cannot describe);
`kusal` (4.03, licence unclear); Kitten mini and nano (2.6-4.2); `semaine`
(3.65-3.99, non-commercial).

**Memory.** A loaded medium voice adds 90-100 MB to a running engine (measured
with `probe --voice` against `serve`: 382 MB warm with the two defaults, then
478, 580, 666, 741 and 839 MB after five more voices). A standalone `say`
process with one voice peaks at 180-250 MB, most of it ONNX Runtime. The
engine loads each language's default voice at start and other voices on first
use, and unloads the least recently used one when the loaded voices would pass
`speech.tts_memory_mb` (300 MB on `pi4`: three voices; 600 on `pi5`, 1500 on
`desktop`, 4000 on `server`, enough for every catalog voice). A Supertonic
speaker is counted as 190 MB although its speakers share one model, so the
budget errs on the safe side. A voice being spoken while it is unloaded
finishes its request.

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

**Speed and pitch.** `speed` is passed to Piper as `length_scale = 1 / speed`
and to Supertonic as its speed factor,
0.5-2.0; `speech.tts_rate` is the default in percent. At 1.5 a 6.2 s Russian
sentence takes 4.6 s. Piper has no pitch control; shifting pitch would need a
resampler or vocoder pass per chunk, so it is not offered.

## Russian text front-end

Before synthesis the engine rewrites the text each voice is given
(`crates/sintra-speech/src/domain/text/`, `application/frontend.rs`):

1. **Clean-up, every language.** Markdown marks, emoji and code fences are
   dropped, list items become sentences, `[text](url)` keeps its text and a
   bare link is read as its host («github точка com»).
2. **Normalisation, Russian.** Numbers become words in the case and gender
   the sentence needs: «до 5 минут» → «до пяти минут», «3 марта» →
   «третьего марта», «в 2026 году» → «в две тысячи двадцать шестом году»,
   «14:30» → «четырнадцать тридцать», «1 250 ₽» → «тысяча двести пятьдесят
   рублей», «$14», «2,5 кг», «+5°C», «3 м/с», «15%», «21-й». Abbreviations are
   expanded («т.е.», «ул. Ленина» → «улице Ленина» after «на»), acronyms
   spelled («МГУ» → «эм-гэ-у») unless read as words («НАТО»), and Latin words
   written in Cyrillic: brands from a table («YouTube» → «ютуб», «на ютубе»),
   others by English spelling rules («Daft Punk» → «дафт панк»).
3. **ё and stress, Russian, `speech.tts_stress`.** RUAccent (MIT) in its tiny
   mode, run in Rust on its ONNX models and dictionaries (`ruaccent-tiny`,
   ADR 0012): ё from a dictionary and, for «все»/«всё», a token classifier;
   stress from a dictionary, a cross-encoder for homographs («замок»,
   «мука») and a character model for unknown words.
4. **Per family.** Vosk voices get `+` before the stressed vowel. Piper and
   Supertonic get ё only: espeak-ng reads `+` as «плюс» and ignores U+0301
   and apostrophes, and Supertonic's durations and spectra do not change
   with either mark beyond its run-to-run variation.

`sintra-speech text [--stress]` prints what a voice is given for each line
of standard input. Sentences are also split for synthesis only where a full
stop is not part of an abbreviation or initial (`sintra_shared::sentences`),
in the core's clause splitter as in the Supertonic and Vosk engines.

**Stress accuracy**, 47 hard words in 45 sentences (homographs «замок»,
«мука», «стоит», «плачу»; «звонит», «торты», «договор», «квартал»; «все» and
«всё»):

| Reader | Right |
|---|---|
| espeak-ng 1.51, as Piper reads | 37 (79%) |
| Vosk's own dictionary | 39 (83%) |
| RUAccent tiny + `tiny2` (this engine, same output as the Python package) | 44 (94%) |
| RUAccent `turbo3.1` homograph model | 45 (96%), 61 ms a sentence, 360 MB |

The front-end costs 7 ms per sentence with stress, 1.8 ms with ё only
(Piper, Supertonic) and under 0.1 ms without RUAccent, against 80-850 ms to
the first audio; RUAccent loads in 0.3 s and takes about 70 MB.

**Round trip** of eight sentences (a question, an exclamation, a date and
time, money and days, an English band on YouTube, a long sentence with «ул.»
and «т.е.», «замок» and «мука», «все» and «всё» with «к 7 вечера»), word
error rate through GigaAM v3 against the spoken form:

| Voices | Before | After |
|---|---|---|
| Piper `ru` (4) | 12.9-17.6% | 2.4-3.5% |
| Supertonic `ru` (10) | 10.6-16.5% | 0-2.4% |
| Vosk (5) | — | 0-2.4% |

Before, «1 250 ₽» was «один двести пятьдесят» or «элидвиса», «2026 года»
lost its ending, «т.е.» was «тэ» and «ул.» vanished; the errors left are
«Daft» and Piper Denis swallowing «Ура!». UTMOS did not move (the same
voices score within ±0.15 between runs).

**Intonation.** Measured on the same voices:

- Replies were cut into clauses at every full stop followed by a space,
  «ул.», «т. е.» and initials included, and Supertonic split its sentences
  the same way. Each piece is synthesized alone, ending with a falling pitch
  and 250 ms of trailed silence: the long sentence above had five pauses of
  210-590 ms in Supertonic F3 before and two (its commas) after.
- Piper and Supertonic end a question as they end a statement (Piper Irina
  -3.3 and -3.7 semitones, Supertonic F3 -2.7 and -1.8 at the last word);
  Vosk rises on a question. No parameter of the first two changes this, so
  questions sound flat in them; the `desktop` default is now a Vosk voice.
- Speech rates are 5.0-6.5 syllables per second for every Russian voice,
  pauses between sentences 150-700 ms, so no per-voice speed is set.
- Spoken replies are asked for short sentences, a comma at each pause, a
  question mark on every question, abbreviations written out and no
  brackets or slashes (`VOICE_PROMPT` in `sintra-agent`).

**Not added.** Silero TTS (CC BY-NC-SA, PyTorch only), Coqui XTTS v2 (CPML,
non-commercial, GPU-sized), F5-TTS Russian and ESpeech (non-commercial
weights, flow matching too slow for a CPU reply), Kokoro (no Russian),
RHVoice (HTS, a separate engine), MMS-TTS (not in the sherpa-onnx releases).
sherpa-onnx 1.13.8 has no other Russian TTS model than the four Piper voices
and Supertonic.

## Recognition quality

Measured on real speech sent through the same path as Discord voice, with the
`server` profile (streaming zipformer, then GigaAM v3 or Parakeet 0.6B v3):

- **Speech.** 50 Golos far-field commands (Russian, spoken to smart speakers),
  20 FLEURS read sentences per language (CC BY 4.0), and 48 commands with the
  name per language read by four catalog voices.
- **Conditions.** Clean at -26 dBFS; quiet at -46 dBFS; pink noise at 10 dB
  SNR; synthetic music (chords and a beat); another speaker 12 dB down; clipping (+20 dB); sessions
  of three or four phrases with 0.35-1.4 s gaps; seven files of noise or music
  only.
- **Path.** 48 kHz stereo, Opus at 64 kbit/s with FEC and 1% packet loss
  (concealed as songbird does), a client noise gate, then the core's
  `SpeakerPipeline` (downmix, resampling to 16 kHz) and its silence tail.
  The 609 files ran through `sintra-speech diagnose --json` and were scored
  for word error rate, empty results, the name, turns and hallucinations.

| Condition | Files | WER before | WER after | Empty before / after | Turns (expected) before / after |
|---|---|---|---|---|---|
| clean | 186 | 10.5% | 7.1% | 4 / 0 | 200 / 190 (186) |
| quiet, -46 dBFS | 74 | 16.6% | 6.6% | 8 / 0 | 68 / 76 (74) |
| noise | 74 | 17.9% | 14.6% | 1 / 1 | 88 / 81 (74) |
| music | 74 | 11.7% | 12.0% | 1 / 0 | 93 / 86 (74) |
| second talker | 74 | 32.1% | 27.6% | 8 / 1 | 69 / 80 (74) |
| clipped | 74 | 7.9% | 6.4% | 0 / 0 | 84 / 76 (74) |
| sessions | 46 | 9.0% | 6.5% | 0 / 0 | 166 / 152 (174) |
| **all** | 602 | **13.8%** | **10.4%** | 22 / 2 | |

The name was heard in 198 and 199 of 208 phrases with it, never in one
without it, and noise or music alone produced no text before or after. Worst
cases before: quiet Golos commands at 33.1% WER with 8 of 30 empty (after:
4.2%, none empty); English commands with 3 of 48 lost (9.7%, after 4.3%);
FLEURS Russian read sentences split into 32 turns for 20 sentences (after 23).

What was wrong, in order of effect:

1. **Quiet speakers were not heard.** Silero VAD misses speech near
   -45 dBFS, a common Discord input level. The [gain control](#pipeline)
   before the VAD lifts it.
2. **The second pass lost turns.** Parakeet TDT returned nothing, or "Yeah.",
   for audio that starts with speech, which every fresh Discord stream does.
   The second pass now gets 0.3 s of silence before and 0.5 s after the turn,
   and the streaming text stands when it still returns nothing.
3. **Read sentences were cut in two.** At 500 ms a pause for breath ended the
   turn, and the agent answered half a sentence. `end_of_turn_ms` is now 700;
   sessions with 0.35-0.6 s gaps between commands merge more (152 turns for
   174 phrases instead of 166), which the agent reads as one request. A pause
   after a conjunction or preposition holds the turn 500 ms longer.
4. **The previous turn's last word started the next one** ("так чем обычно",
   "здравствуйте европы"): the 1 s pre-roll reached back into it. It is
   cleared at the end of each turn.
5. **A desktop ran the Pi models.** The example configuration and the
   built-in default said `pi4`, so a machine with 16 GB used the small models
   without a second pass; the streaming recognizers alone score 30% WER on
   this set. The default is now `auto`.

A gain control that recovered within 2 s made the second talker worse (25%
WER on English commands with another speaker 12 dB down, against 9.2% without gain
control), because it lifted the other voice after each phrase; the slower
release brought it to 3.9%.

Names that are still missed are glued forms such as «синтрад» and "sintrap"
(4 of 72), which the recognizer's name bias does not reach. Reproduce a problem with
`sintra-speech diagnose` ([voice-troubleshooting.md](voice-troubleshooting.md#what-the-engine-heard)).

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

### Per profile

`sintra-speech transcribe` over the same recordings with each profile's
default models: 32 Russian and 64 English phrases with the name, clean and
with noise at 12 dB SNR, plus LibriSpeech for English. Names counts phrases
where the transcript contains the assistant's name. Latency is in
[Voice](voice.md#latency-and-memory-server-profile).

| Profile | Lang | WER clean / noisy / LibriSpeech | Names clean, noisy | Peak RSS |
|---|---|---|---|---|
| `pi4` | ru | 11.0 / 15.0% / — | 23/32, 21/32 | 101 MiB |
| `pi4` | en | 42.1 / 45.6 / 5.2% | 0/64, 0/64 | 101 MiB |
| `desktop` | ru | 1.5 / 5.0% / — | 29/32, 27/32 | 377 MiB |
| `desktop` | en | 8.1 / 4.2 / 2.6% | 58/64, 59/64 | 377 MiB |
| `server` | ru | 1.5 / 5.0% / — | 29/32, 27/32 | 368 MiB |
| `server` | en | 4.4 / 4.0 / 2.6% | 60/64, 56/64 | 1120 MiB |

## Protocol

Messages are in `crates/sintra-speech-protocol`. Each is one frame: a 4-byte
big-endian length and the `postcard` encoding of `CoreToSpeech` or
`SpeechToCore`; frames over 1 MiB are refused. The client sends `Hello` with
`PROTOCOL_VERSION` and waits for `Ready`, which lists the loaded languages; a
version mismatch gets an `Error` and the connection closes. Version 2 added
`voice` and `speed` to `Synthesize`; postcard has no optional trailing fields,
so a version 1 core and a version 2 engine refuse each other at `Hello`.
Version 3 added `Stats`: every two seconds the core asks for them and the
engine answers with its counters and timings since the last answer
(recognition and synthesis times, real-time factor, busy time per stage; see
[metrics.md](metrics.md)), never text or audio. `sintra` and
`sintra-speech` ship together, so upgrade both. `Health` answers with the
open streams and uptime.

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
