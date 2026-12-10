# 0008. sherpa-onnx 1.13 as shared libraries

- Status: accepted
- Date: 2026-12-10

## Context
ADR 0006 pinned `sherpa-onnx` 2.0.3. Since 2.0, sherpa-onnx no longer bundles
the espeak-ng phonemizer: a Piper (VITS) voice fails with "phoneme_codepoints is
empty, no lexicon, and no frontend available" unless the caller phonemizes the
text itself. Piper voices are the only Russian voices that run in real time on
a Pi 4 (docs/voice.md). Phonemizing in Rust means either binding the espeak-ng
C library (another native build to cross-compile) or a young pure-Rust port.

The crate links its prebuilt C libraries statically by default. ONNX Runtime
for aarch64 glibc is distributed as a shared library, and static linking pulls
a C++ runtime into the binary that zig's linker would have to resolve.

## Decision
- Use `sherpa-onnx` 1.13.8, the last release with espeak-ng inside, pinned with
  `=` because the version also names the native archive. Its Rust API matches
  2.0.3 for VAD, streaming ASR and TTS.
- Link with the `shared` feature: ship `libsherpa-onnx-c-api.so` and
  `libonnxruntime.so` next to `sintra-speech`, found through an `$ORIGIN`
  rpath set in `crates/sintra-speech/build.rs`.
- espeak-ng is GPL-3.0; Sintra is GPL-3.0-or-later (ADR 0002), so bundling it
  needs no licence boundary.

## Consequences
- Piper voices work for Russian and English without a separate phonemizer.
- The prebuilt libraries need glibc 2.17 and libstdc++ (GLIBCXX 3.4.19), present
  on every supported Raspberry Pi OS; static musl builds of `sintra-speech` stay
  ruled out.
- Release archives carry three files for speech; moving the binary alone breaks
  it.
- Moving to sherpa-onnx 2.x later needs a phonemizer that feeds
  `GenerationConfig::phoneme_codepoints`; revisit when a maintained Rust
  espeak-ng binding or port exists.
