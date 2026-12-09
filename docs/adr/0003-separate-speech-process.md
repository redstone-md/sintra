# 0003. Local speech in a separate process

- Status: accepted
- Date: 2026-12-09

## Context
Local STT, TTS, VAD and keyword spotting use sherpa-onnx and ONNX Runtime, which
are C++ and parse untrusted audio. The Pi 4 is the reference target, but a user
may have a stronger machine in the LAN.

## Decision
Run local speech in `sintra-speech`, connected to `sintra` over a Unix socket (or
TCP in the LAN). The protocol (`crates/sintra-speech-protocol`) carries 16 kHz
PCM frames in, events and synthesized audio out. Discord voice, the mixer and
cloud speech clients stay in `sintra`.

## Consequences
- A native crash in speech does not drop text channels or the voice connection.
- Speech can move to another machine without code changes.
- Each audio frame crosses a socket; on a Unix socket this costs microseconds.
- Two binaries to package and supervise.
