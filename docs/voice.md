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

## Wake word

No ready model for "Синтра" exists. Options, in order of preference:

1. **Addressed mode** (no training): the name is matched on the streaming
   transcript. Works for both languages today. The default `listen` turns on
   both `wake` and `addressed`, so this mode works while no wake model is
   installed.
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

## Discord specifics

- Discord requires DAVE end-to-end encryption for voice since 1 March 2026.
  `songbird` 0.6.1 decrypts per user with `davey`; M0 verifies receive on a live
  channel. Stage channels are exempt from DAVE.
- Discord delivers each speaker as a separate stream, and the bot's own output is
  not in it, so no echo cancellation is needed.
