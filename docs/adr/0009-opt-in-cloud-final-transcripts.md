# 0009. Opt-in cloud final transcripts through NVIDIA's hosted Whisper

- Status: accepted
- Date: 2026-12-10

## Context
The small streaming models that fit a Raspberry Pi mishear names, loanwords
and the first word of a turn ([speech.md](../speech.md#measurements)). NVIDIA
hosts Whisper large-v3 for free on build.nvidia.com (up to 40 requests a
minute) behind the Riva gRPC API on `grpc.nvcf.nvidia.com:443`; it only offers
offline recognition of a whole recording. The owner's decision so far was
local-only speech: the voices of everyone in a Discord channel should not
leave the machine without a deliberate choice.

## Decision
- Keep VAD, activity and partial transcripts local, and let only the final
  transcript of each finished utterance come from the cloud:
  `[speech] final_recognizer = "nvidia"`, default `"local"`. Turning it on is
  the owner's explicit choice; the docs, the example config, the dashboard and
  the start-up log say that the audio leaves the machine.
- The call lives in `sintra-speech`, which holds the utterance's audio, behind
  a `FinalRecognizer` port (`crates/sintra-speech/src/domain/final_recognizer.rs`)
  and a final pass that keeps finals in order per stream. This narrows ADR 0003,
  which kept cloud speech clients in `sintra`: sending the audio back to the
  core would double the traffic on the socket for no gain.
- Every failure, timeout (2.5 s by default), empty or invented-looking answer
  gives the local final; a breaker pauses the cloud after repeated failures,
  a rate limit or a refused key.
- The Riva client is its own crate (`sintra-riva`) on tonic and prost, with
  the MIT-licensed Riva protos vendored and compiled at build time by a
  bundled `protoc`, so the generated code stays out of `src` and no system
  protobuf compiler is needed. TLS is rustls with ring and the Mozilla roots,
  as everywhere else (ADR 0006).
- The key is `NVIDIA_API_KEY` from the environment or `sintra.secrets.toml`,
  never `sintra.toml`. The endpoint and function id are file-only, so the
  dashboard cannot send the key elsewhere.

## Consequences
- Better finals for those who accept sending audio to NVIDIA, with no change
  in barge-in or addressing and the same behaviour offline.
- A final can arrive after the next utterance's partials; the core already
  treats each event on its own.
- A turn's answer waits for the cloud's round trip, bounded by the timeout.
- The trial tier's rate limit and terms bind every user who turns it on.
- The same client reaches a self-hosted Riva or Whisper NIM in the LAN.
- tonic, prost and a build-time protoc join the dependencies.
