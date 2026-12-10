//! Models Sintra knows how to download, with pinned checksums.
//!
//! Every archive comes from the official k2-fsa/sherpa-onnx GitHub releases. The
//! SHA-256 of each archive is pinned here, so a replaced or corrupted download
//! is refused rather than loaded into ONNX Runtime.

use sintra_config::Profile;
use sintra_shared::Locale;

/// What a model does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelKind {
    /// Voice activity detection.
    Vad,
    /// Streaming speech recognition (zipformer transducer).
    Stt,
    /// Speech synthesis (Piper VITS voice with espeak-ng data).
    Tts,
}

impl ModelKind {
    /// Short label for listings.
    pub fn label(self) -> &'static str {
        match self {
            Self::Vad => "vad",
            Self::Stt => "stt",
            Self::Tts => "tts",
        }
    }
}

/// The files of a transducer recognizer, relative to the model directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransducerFiles {
    /// Encoder network.
    pub encoder: &'static str,
    /// Decoder network.
    pub decoder: &'static str,
    /// Joiner network.
    pub joiner: &'static str,
    /// Token table.
    pub tokens: &'static str,
}

/// The files of a Piper voice, relative to the model directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceFiles {
    /// The VITS network.
    pub model: &'static str,
    /// Token table.
    pub tokens: &'static str,
    /// espeak-ng data directory used for phonemes.
    pub data_dir: &'static str,
}

/// How a model's files are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// One ONNX file.
    Single(&'static str),
    /// A streaming transducer.
    Transducer(TransducerFiles),
    /// A Piper voice.
    Voice(VoiceFiles),
}

/// One downloadable model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelSpec {
    /// Name used in `sintra.toml` and on the command line.
    pub name: &'static str,
    /// What it does.
    pub kind: ModelKind,
    /// Language, or `None` for language-independent models.
    pub locale: Option<Locale>,
    /// Download URL.
    pub url: &'static str,
    /// SHA-256 of the downloaded file, lower-case hex.
    pub sha256: &'static str,
    /// Size of the download in bytes.
    pub size: u64,
    /// Top-level directory inside the archive; the model directory's name.
    pub dir: &'static str,
    /// Files to load.
    pub layout: Layout,
    /// Licence of the model and its training data.
    pub licence: &'static str,
}

impl ModelSpec {
    /// Whether the download is a `.tar.bz2` archive rather than one file.
    pub fn is_archive(&self) -> bool {
        self.url.ends_with(".tar.bz2")
    }

    /// Archive entries to keep, relative to [`ModelSpec::dir`]: the loaded
    /// files and the espeak-ng data. Test WAVs and fp32 duplicates are skipped
    /// to save space on the SD card.
    pub fn keeps(&self, relative: &str) -> bool {
        match self.layout {
            Layout::Single(file) => relative == file,
            Layout::Transducer(t) => [t.encoder, t.decoder, t.joiner, t.tokens]
                .iter()
                .chain(["bpe.model", "README.md"].iter())
                .any(|f| *f == relative),
            Layout::Voice(v) => {
                relative == v.model
                    || relative == v.tokens
                    || relative == "MODEL_CARD"
                    || relative.starts_with(&format!("{}/", v.data_dir))
            }
        }
    }
}

#[cfg(test)]
const ASR: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/";
#[cfg(test)]
const TTS: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/";

const fn voice(file: &'static str) -> Layout {
    Layout::Voice(VoiceFiles {
        model: file,
        tokens: "tokens.txt",
        data_dir: "espeak-ng-data",
    })
}

/// Every known model.
pub const CATALOG: &[ModelSpec] = &[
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
        name: "piper-ru-dmitri",
        kind: ModelKind::Tts,
        locale: Some(Locale::Ru),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/vits-piper-ru_RU-dmitri-medium.tar.bz2",
        sha256: "c86d0803737de13d441923ff3b3f309482fab8d7af3ec85949942809eb9a3660",
        size: 67_188_551,
        dir: "vits-piper-ru_RU-dmitri-medium",
        layout: voice("ru_RU-dmitri-medium.onnx"),
        licence: "MIT voice, CC0 dataset",
    },
    ModelSpec {
        name: "piper-ru-denis",
        kind: ModelKind::Tts,
        locale: Some(Locale::Ru),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/vits-piper-ru_RU-denis-medium.tar.bz2",
        sha256: "efa4c18e0b5e32b81d1b6df36b9d312831e5d545200e27848ef926a4cd930300",
        size: 67_190_991,
        dir: "vits-piper-ru_RU-denis-medium",
        layout: voice("ru_RU-denis-medium.onnx"),
        licence: "MIT voice, CC0 dataset",
    },
    ModelSpec {
        name: "piper-ru-irina",
        kind: ModelKind::Tts,
        locale: Some(Locale::Ru),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/vits-piper-ru_RU-irina-medium.tar.bz2",
        sha256: "1fc0f54e5e084fe287c07909f2f6e0ba6d857864cf800e3ab80286a4e8233008",
        size: 67_153_308,
        dir: "vits-piper-ru_RU-irina-medium",
        layout: voice("ru_RU-irina-medium.onnx"),
        licence: "MIT voice, dataset licence unknown",
    },
    ModelSpec {
        name: "piper-en-ljspeech",
        kind: ModelKind::Tts,
        locale: Some(Locale::En),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/vits-piper-en_US-ljspeech-medium.tar.bz2",
        sha256: "3dfb4b759d8be032a4903a9538d128b0fda2a06ab1de6cbc2d93a97e2dd83dba",
        size: 67_169_893,
        dir: "vits-piper-en_US-ljspeech-medium",
        layout: voice("en_US-ljspeech-medium.onnx"),
        licence: "MIT voice, public-domain dataset",
    },
    ModelSpec {
        name: "piper-en-amy-low",
        kind: ModelKind::Tts,
        locale: Some(Locale::En),
        url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/vits-piper-en_US-amy-low.tar.bz2",
        sha256: "c70f5284a09a7fd4ed203b39b2ff51cac1432b422b852eb647b481dade3cf639",
        size: 67_095_344,
        dir: "vits-piper-en_US-amy-low",
        layout: voice("en_US-amy-low.onnx"),
        licence: "MIT voice, mimic3 dataset (see its licence)",
    },
];

/// Looks a model up by name.
pub fn find(name: &str) -> Option<&'static ModelSpec> {
    CATALOG.iter().find(|m| m.name == name)
}

/// The model a profile uses for a language when `sintra.toml` names none. All
/// profiles share the defaults today: they were chosen to run on a Pi 4, and a
/// stronger machine gets lower latency from the same models.
pub fn default_for(_profile: Profile, kind: ModelKind, locale: Locale) -> &'static str {
    match (kind, locale) {
        (ModelKind::Vad, _) => "silero-vad",
        (ModelKind::Stt, Locale::Ru) => "zipformer-ru-small",
        (ModelKind::Stt, Locale::En) => "zipformer-en-20m",
        (ModelKind::Tts, Locale::Ru) => "piper-ru-dmitri",
        (ModelKind::Tts, Locale::En) => "piper-en-ljspeech",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_defaults_exist_with_the_right_kind() {
        for (i, a) in CATALOG.iter().enumerate() {
            assert!(CATALOG[i + 1..].iter().all(|b| b.name != a.name));
            assert_eq!(a.sha256.len(), 64, "{}", a.name);
            assert!(a.url.starts_with(ASR) || a.url.starts_with(TTS));
        }
        for locale in [Locale::Ru, Locale::En] {
            for kind in [ModelKind::Vad, ModelKind::Stt, ModelKind::Tts] {
                let spec = find(default_for(Profile::Pi4, kind, locale)).unwrap();
                assert_eq!(spec.kind, kind);
                assert!(spec.locale.is_none_or(|l| l == locale));
            }
        }
    }
}
