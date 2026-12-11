//! A downloadable model and the layout of its files.

use super::MANIFEST;
use super::voice_info::VoiceInfo;
use serde::Serialize;
use sintra_shared::Locale;
use std::path::Path;

/// What a model does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ModelKind {
    /// Voice activity detection.
    Vad,
    /// Streaming speech recognition (zipformer transducer): partial
    /// transcripts while someone speaks.
    Stt,
    /// Offline recognition that decodes a finished utterance again for a
    /// more accurate final transcript.
    SecondPass,
    /// Speech synthesis.
    Tts,
    /// The Russian text front-end's stress and ё models.
    Stress,
}

impl ModelKind {
    /// Short label for listings.
    pub fn label(self) -> &'static str {
        match self {
            Self::Vad => "vad",
            Self::Stt => "stt",
            Self::SecondPass => "stt2",
            Self::Tts => "tts",
            Self::Stress => "text",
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

/// An offline transducer used as the second pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OfflineFiles {
    /// The networks and tokens.
    pub transducer: TransducerFiles,
    /// NeMo export (GigaAM, Parakeet) rather than an icefall zipformer.
    pub nemo: bool,
    /// Hotword bias per token for the assistant's name at the default
    /// `speech.name_boost`. Character vocabularies need less than BPE ones:
    /// GigaAM's name hit rate falls from 29/32 to 13/32 between 1.0 and 2.5.
    pub name_boost: f32,
}

/// The files of a voice, relative to the model directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceFiles {
    /// A Piper (VITS) voice phonemized by espeak-ng.
    Piper {
        /// The VITS network.
        model: &'static str,
        /// Token table.
        tokens: &'static str,
        /// espeak-ng data directory used for phonemes.
        data_dir: &'static str,
    },
    /// One speaker of the Supertonic multi-speaker, multi-language model,
    /// which reads text with its own frontend.
    Supertonic {
        /// Speaker index in `voice.bin`.
        speaker: i32,
    },
    /// One speaker of a Vosk TTS VITS model, phonemized by its own
    /// dictionary and rules, which read `+` stress marks.
    Vosk {
        /// Speaker id of the multi-speaker network.
        speaker: i64,
    },
}

impl VoiceFiles {
    /// The files of a Vosk TTS install.
    pub const VOSK: [&'static str; 3] = ["model.onnx", "config.json", "dictionary"];

    /// The files of a Supertonic install; every speaker shares them.
    pub const SUPERTONIC: [&'static str; 7] = [
        "duration_predictor.int8.onnx",
        "text_encoder.int8.onnx",
        "vector_estimator.int8.onnx",
        "vocoder.int8.onnx",
        "tts.json",
        "unicode_indexer.bin",
        "voice.bin",
    ];
}

/// How a model's files are laid out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Layout {
    /// One ONNX file.
    Single(&'static str),
    /// A streaming transducer.
    Transducer(TransducerFiles),
    /// An offline transducer for the second pass.
    Offline(OfflineFiles),
    /// A voice and what people need to know to pick it.
    Voice(VoiceFiles, VoiceInfo),
    /// Files fetched one by one, each with its own pin; the model's
    /// `sha256` is that of their `sha256sum` listing.
    Files(&'static [RemoteFile]),
}

/// One file of a [`Layout::Files`] model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteFile {
    /// Path inside the model directory.
    pub path: &'static str,
    /// Download URL.
    pub url: &'static str,
    /// SHA-256, lower-case hex.
    pub sha256: &'static str,
    /// Size in bytes.
    pub size: u64,
}

/// One downloadable model.
#[derive(Debug, Clone, Copy, PartialEq)]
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
    /// Speakers of one multi-speaker model share it.
    pub dir: &'static str,
    /// Files to load.
    pub layout: Layout,
    /// Licence of the model and its training data.
    pub licence: &'static str,
}

impl ModelSpec {
    /// Whether the download is a `.tar.bz2` or `.zip` archive rather than
    /// one file.
    pub fn is_archive(&self) -> bool {
        self.url.ends_with(".tar.bz2") || self.url.ends_with(".zip")
    }

    /// The voice description, for TTS models.
    pub fn voice(&self) -> Option<&VoiceInfo> {
        match &self.layout {
            Layout::Voice(_, info) => Some(info),
            _ => None,
        }
    }

    /// Whether the model is fully installed under `models_dir`.
    pub fn installed_in(&self, models_dir: &Path) -> bool {
        models_dir.join(self.dir).join(MANIFEST).is_file()
    }

    /// Archive entries to keep, relative to [`ModelSpec::dir`]: the loaded
    /// files, licences and the espeak-ng data. Test WAVs, export scripts and
    /// fp32 duplicates are skipped to save disk space.
    pub fn keeps(&self, relative: &str) -> bool {
        let notes = ["README.md", "LICENSE", "MODEL_CARD"];
        let transducer = |t: &TransducerFiles| {
            [t.encoder, t.decoder, t.joiner, t.tokens, "bpe.model"]
                .iter()
                .chain(notes.iter())
                .any(|f| *f == relative)
        };
        match &self.layout {
            Layout::Single(file) => relative == *file,
            Layout::Transducer(t) => transducer(t),
            Layout::Offline(o) => transducer(&o.transducer),
            Layout::Voice(
                VoiceFiles::Piper {
                    model,
                    tokens,
                    data_dir,
                },
                _,
            ) => {
                relative == *model
                    || relative == *tokens
                    || notes.contains(&relative)
                    || relative.starts_with(&format!("{data_dir}/"))
            }
            Layout::Voice(VoiceFiles::Supertonic { .. }, _) => {
                VoiceFiles::SUPERTONIC.contains(&relative) || notes.contains(&relative)
            }
            Layout::Voice(VoiceFiles::Vosk { .. }, _) => VoiceFiles::VOSK.contains(&relative),
            Layout::Files(files) => files.iter().any(|f| f.path == relative),
        }
    }
}
