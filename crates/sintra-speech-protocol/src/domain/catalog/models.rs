//! Voice activity detection and speech recognition models.

use super::{Layout, ModelKind, ModelSpec, TransducerFiles};
use sintra_shared::Locale;

/// The VAD and the recognizers.
pub(super) const MODELS: &[ModelSpec] = &[
    ModelSpec {
        name: "silero-vad",
        kind: ModelKind::Vad,
        locale: None,
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/silero_vad.onnx",
        sha256: "9e2449e1087496d8d4caba907f23e0bd3f78d91fa552479bb9c23ac09cbb1fd6",
        size: 643_854,
        dir: "silero-vad",
        layout: Layout::Single("silero_vad.onnx"),
        licence: "MIT",
    },
    ModelSpec {
        name: "zipformer-ru-small",
        kind: ModelKind::Stt,
        locale: Some(Locale::Ru),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-streaming-zipformer-small-ru-vosk-int8-2025-08-16.tar.bz2",
        sha256: "6ba68a01ff3c5445aaf2d61e9b97b026f1149dcc9049d11af3f44f55176341d8",
        size: 24_110_855,
        dir: "sherpa-onnx-streaming-zipformer-small-ru-vosk-int8-2025-08-16",
        layout: Layout::Transducer(TransducerFiles {
            encoder: "encoder.int8.onnx",
            decoder: "decoder.onnx",
            joiner: "joiner.int8.onnx",
            tokens: "tokens.txt",
        }),
        licence: "Apache-2.0",
    },
    ModelSpec {
        name: "zipformer-en-20m",
        kind: ModelKind::Stt,
        locale: Some(Locale::En),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-streaming-zipformer-en-20M-2023-02-17.tar.bz2",
        sha256: "9c559283e8498d3fe95913c79ca1cb454bb26281ac2b102b41306c7d752765d9",
        size: 127_887_156,
        dir: "sherpa-onnx-streaming-zipformer-en-20M-2023-02-17",
        layout: Layout::Transducer(TransducerFiles {
            encoder: "encoder-epoch-99-avg-1.int8.onnx",
            decoder: "decoder-epoch-99-avg-1.int8.onnx",
            joiner: "joiner-epoch-99-avg-1.int8.onnx",
            tokens: "tokens.txt",
        }),
        licence: "Apache-2.0",
    },
    ModelSpec {
        name: "zipformer-en-large",
        kind: ModelKind::Stt,
        locale: Some(Locale::En),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-streaming-zipformer-en-2023-06-26.tar.bz2",
        sha256: "639e25b578e9e997131402199419c13a941f8e4e198e2da1ce57dbf5cf401282",
        size: 310_414_022,
        dir: "sherpa-onnx-streaming-zipformer-en-2023-06-26",
        layout: Layout::Transducer(TransducerFiles {
            encoder: "encoder-epoch-99-avg-1-chunk-16-left-128.int8.onnx",
            decoder: "decoder-epoch-99-avg-1-chunk-16-left-128.int8.onnx",
            joiner: "joiner-epoch-99-avg-1-chunk-16-left-128.int8.onnx",
            tokens: "tokens.txt",
        }),
        licence: "Apache-2.0",
    },
];
