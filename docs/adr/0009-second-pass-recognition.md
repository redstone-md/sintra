# 0009. Second-pass recognition for the final transcript

- Status: accepted
- Date: 2026-12-10

## Context
The streaming recognizers that run on a Pi 4 (`zipformer-ru-small`,
`zipformer-en-20m`) give partial transcripts within tens of milliseconds, which
barge-in and the follow-up window need. Their final text is weak: on
synthesized commands they hear «Синтра» in 9 of 32 Russian phrases without the
hotword bias and 23 of 32 with it, and the English model loses the leading name
in all 64 English phrases, whatever the bias. No larger streaming Russian
transducer exists for sherpa-onnx; the streaming Russian CTC model T-one
measured 40% WER against 22%.

Offline (non-streaming) models see the whole utterance and are far more
accurate: GigaAM v3 (Russian, MIT) and NVIDIA Parakeet TDT (English, CC-BY-4.0)
reach 1.5-6% WER and 27-62 of 64 name hits on the same clips, at an RTF of
0.04-0.12 on two x86 threads. sherpa-onnx 1.13.8 runs both as NeMo
transducers with modified beam search and hotwords.

## Decision
- Keep the streaming recognizer for `Partial` events. With a second-pass model
  for the language, keep the utterance's audio (up to 30 s) and, when the VAD
  ends the turn, decode it with the offline model; that text is the `Final`.
  On an error or a longer turn the streaming final is used.
- Bias both passes toward the assistant's name. Each second-pass model carries
  its own per-token boost in the catalog, scaled by `speech.name_boost`;
  character vocabularies need less than BPE ones.
- `speech.second_pass` turns it on or off; unset, the `desktop` and `server`
  profiles enable it, and a missing model is skipped with a warning. Second
  decodes share the profile's decoder slots with streaming decodes.

## Consequences
- The final transcript arrives later: the second decode adds 100-350 ms on the
  4-core test host, about half of that on a Ryzen 5 3600X.
- Memory grows by 280 MB (GigaAM) and 190-780 MB (Parakeet), so Pi profiles
  keep it off.
- Partial and final text can differ; the core already treats the final as
  authoritative.
- Offline models write punctuation and case; the engine lower-cases and strips
  punctuation so the core's grammars see the same style from both passes.
