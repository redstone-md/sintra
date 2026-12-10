//! Offline recognizers for the second pass over a finished utterance.
//!
//! Chosen by word error rate and name hits on synthesized commands and
//! LibriSpeech clips (docs/speech.md#second-pass). All are NeMo transducers,
//! which sherpa-onnx 1.13.8 decodes with modified beam search and hotwords.

use super::{Layout, ModelKind, ModelSpec, OfflineFiles, TransducerFiles};
use sintra_shared::Locale;

/// The second-pass recognizers.
pub(super) const MODELS: &[ModelSpec] = &[
    ModelSpec {
        name: "gigaam-v3-ru",
        kind: ModelKind::SecondPass,
        locale: Some(Locale::Ru),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-transducer-giga-am-v3-russian-2025-12-16.tar.bz2",
        sha256: "20a439491904b839f35eb8efaa3d99cbfaaad0c6dcba22d06ff218bb0056772d",
        size: 167_388_020,
        dir: "sherpa-onnx-nemo-transducer-giga-am-v3-russian-2025-12-16",
        layout: Layout::Offline(OfflineFiles {
            transducer: TransducerFiles {
                encoder: "encoder.int8.onnx",
                decoder: "decoder.onnx",
                joiner: "joiner.onnx",
                tokens: "tokens.txt",
            },
            nemo: true,
            name_boost: 1.0,
        }),
        licence: "MIT (GigaAM v3, SberDevices)",
    },
    ModelSpec {
        name: "parakeet-tdt-110m-en",
        kind: ModelKind::SecondPass,
        locale: Some(Locale::En),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet_tdt_transducer_110m-en-36000-int8.tar.bz2",
        sha256: "f628312e9fdf8686374cb01a69425c41732529d540860311f16f37cbc32cfe9b",
        size: 108_035_095,
        dir: "sherpa-onnx-nemo-parakeet_tdt_transducer_110m-en-36000-int8",
        layout: Layout::Offline(OfflineFiles {
            transducer: TransducerFiles {
                encoder: "encoder.int8.onnx",
                decoder: "decoder.int8.onnx",
                joiner: "joiner.int8.onnx",
                tokens: "tokens.txt",
            },
            nemo: true,
            name_boost: 2.0,
        }),
        licence: "CC-BY-4.0 (NVIDIA parakeet-tdt_ctc-110m)",
    },
    ModelSpec {
        name: "parakeet-tdt-0.6b-v3",
        kind: ModelKind::SecondPass,
        locale: Some(Locale::En),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2",
        sha256: "1495e91b59d7fc53ddca91f3431758ec99f8fa253fdb0e1e851be0f72b14b0f9",
        size: 487_211_443,
        dir: "sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8",
        layout: Layout::Offline(OfflineFiles {
            transducer: TransducerFiles {
                encoder: "encoder.int8.onnx",
                decoder: "decoder.int8.onnx",
                joiner: "joiner.int8.onnx",
                tokens: "tokens.txt",
            },
            nemo: true,
            name_boost: 2.0,
        }),
        licence: "CC-BY-4.0 (NVIDIA parakeet-tdt-0.6b-v3)",
    },
];
