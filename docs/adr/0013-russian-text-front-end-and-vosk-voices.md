# 0013. A Russian text front-end and Vosk voices on ONNX Runtime through `ort`

- Status: accepted
- Date: 2026-12-11

## Context
Russian replies sounded wrong in three measured ways (docs/speech.md,
"Russian text front-end"). Digits, dates, units, money, abbreviations and
Latin words reached the voices as written: espeak-ng read «1 250 ₽» as «один
двести пятьдесят», «т.е.» as «тэ е» and «YouTube» with English phonemes, and
Supertonic skipped what it could not read. espeak-ng stressed 79% of 47 tricky
words right («договор», «мука», «звонит»); it reads `+` as «плюс» and ignores
U+0301, and Supertonic's audio does not change with either, so neither family
can be given stress. Every split at «ул.», «т. е.» or an initial dropped the
pitch and paused mid-phrase.

RUAccent (MIT, `ruaccent` 1.6.0 of November 2026) restores ё and stresses
words from dictionaries, a character model and a homograph cross-encoder, all
ONNX. Its tiny mode with the `tiny2` homograph model scored 44 of 47, at 3 ms
a line and 28 MB of files. It is a Python package; the engine is Rust.

Vosk TTS (Alpha Cephei, Apache-2.0) ships Russian VITS models in ONNX with
their own phonemizer, which reads `+` stress marks. sherpa-onnx 1.13.8 cannot
load them: their inputs and phonemizer are Vosk's own. The sherpa-onnx
archive already ships `libonnxruntime` 1.28.

## Decision
- Text normalisation (numbers by case and gender, dates, times, units,
  money, abbreviations, acronyms, Latin words) is written in Rust in the
  engine's domain layer. No maintained crate declines Russian numerals by
  case; `chislo` and `russian_numbers` write the nominative only.
- RUAccent's tiny-mode pipeline is followed in Rust on its own ONNX models
  and dictionaries, which are downloaded from a pinned Hugging Face revision
  with a SHA-256 per file (`ruaccent-tiny`, `speech.tts_stress`). Its output
  matches the Python package's line for line on the test set.
- ONNX networks that sherpa-onnx does not run go through the `ort` crate
  (=2.0.0-rc.13, the last release whose API stops at ONNX Runtime 1.28) with
  `load-dynamic`, bound to the `libonnxruntime` that sherpa-onnx ships next
  to the binary. BERT tokenizers come from `tokenizers` 0.23 (Hugging Face,
  Apache-2.0) without its default features.
- The five speakers of `vosk-model-tts-ru-0.7-multi` join the catalog as
  `vosk-ru-*`, downloaded from alphacephei.com with a pinned SHA-256. Their
  phonemizer is ported from vosk-tts `g2p.py`; dictionary readings that the
  rules get wrong are kept in memory.
- Each voice family states how it takes stress: Vosk gets `+` marks, Piper
  and Supertonic get ё only.

## Consequences
- One ONNX Runtime serves both libraries; nothing new is linked and the
  build needs no download. `ort` is a release candidate pinned exactly; an
  upgrade of sherpa-onnx's ONNX Runtime needs a matching `ort` release.
- The front-end adds about 3-8 ms per sentence and 60 MB of RAM with
  RUAccent loaded. Without the models the text is still normalised.
- A Vosk voice takes about 3.5 s to load (network and dictionary) and about
  260 MB while loaded; every speaker shares one copy.
- The catalog fetches from two more hosts: alphacephei.com and
  huggingface.co.
