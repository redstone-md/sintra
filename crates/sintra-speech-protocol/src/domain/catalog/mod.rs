//! Models Sintra knows how to download, with pinned checksums.
//!
//! Every archive comes from the official k2-fsa/sherpa-onnx GitHub releases. The
//! SHA-256 of each archive is pinned here, so a replaced or corrupted download
//! is refused rather than loaded into ONNX Runtime. The catalog is shared by
//! the engine, which downloads and loads models, and the core, which names
//! voices to people and checks what is installed.

mod models;
mod piper;
mod voices;

use serde::Serialize;
use sintra_shared::Locale;
use std::path::Path;

pub use voices::sample_text;

/// Manifest file the engine writes into a model directory once a model is
/// fully installed; its presence means "installed".
pub const MANIFEST: &str = ".sintra-model.json";

/// What a model does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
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
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Layout {
    /// One ONNX file.
    Single(&'static str),
    /// A streaming transducer.
    Transducer(TransducerFiles),
    /// A Piper voice and what people need to know to pick it.
    Voice(VoiceFiles, VoiceInfo),
}

/// Grammatical gender of a voice, for "switch to the male voice".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Gender {
    /// Female speaker.
    Female,
    /// Male speaker.
    Male,
}

/// Piper quality tier: `low` voices are 16 kHz, `medium` 22.05 kHz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    /// 16 kHz, smaller network.
    Low,
    /// 22.05 kHz.
    Medium,
}

/// What a voice sounds like and what it costs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct VoiceInfo {
    /// Speaker name as people say it, such as "Irina".
    pub speaker: &'static str,
    /// Accent region: `RU`, `US` or `GB`.
    pub region: &'static str,
    /// Speaker's gender.
    pub gender: Gender,
    /// Quality tier.
    pub quality: Quality,
    /// Lower-case spoken forms of the name, Russian cases included, that
    /// select the voice in a phrase.
    pub aliases: &'static [&'static str],
    /// Whether the training data's licence allows commercial use.
    pub commercial: bool,
    /// Gain that brings the voice to the common loudness, in dB.
    pub gain_db: f32,
    /// Resident memory the loaded voice adds to the engine, in MB.
    pub rss_mb: u32,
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
    /// files and the espeak-ng data. Test WAVs and fp32 duplicates are skipped
    /// to save space on the SD card.
    pub fn keeps(&self, relative: &str) -> bool {
        match self.layout {
            Layout::Single(file) => relative == file,
            Layout::Transducer(t) => [t.encoder, t.decoder, t.joiner, t.tokens]
                .iter()
                .chain(["bpe.model", "README.md"].iter())
                .any(|f| *f == relative),
            Layout::Voice(v, _) => {
                relative == v.model
                    || relative == v.tokens
                    || relative == "MODEL_CARD"
                    || relative.starts_with(&format!("{}/", v.data_dir))
            }
        }
    }
}

/// Every known model: the VAD and recognizers, then the voices.
pub fn all() -> impl Iterator<Item = &'static ModelSpec> {
    models::MODELS.iter().chain(voices::VOICES)
}

/// Looks a model up by name.
pub fn find(name: &str) -> Option<&'static ModelSpec> {
    all().find(|m| m.name == name)
}

/// The voices of a language, in catalog order.
pub fn voices(locale: Locale) -> impl Iterator<Item = &'static ModelSpec> {
    voices::VOICES
        .iter()
        .filter(move |m| m.locale == Some(locale))
}

/// The voice a phrase names: a catalog name, a speaker name or one of its
/// spoken forms ("ирины", "Irina"), case-insensitive. `locale` limits the
/// search to one language.
pub fn voice_named(name: &str, locale: Option<Locale>) -> Option<&'static ModelSpec> {
    let name = name.trim().to_lowercase();
    voices::VOICES
        .iter()
        .filter(|m| locale.is_none_or(|l| m.locale == Some(l)))
        .find(|m| {
            m.name == name
                || m.voice().is_some_and(|v| {
                    v.speaker.to_lowercase() == name || v.aliases.contains(&name.as_str())
                })
        })
}

/// The model used for a language when `sintra.toml` names none. All profiles
/// share the defaults: they were chosen to run on a Pi 4, and a stronger
/// machine gets lower latency from the same models.
pub fn default_for(kind: ModelKind, locale: Locale) -> &'static str {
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

    const RELEASES: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/";

    #[test]
    fn names_aliases_and_hashes_are_sound_and_defaults_exist() {
        let all: Vec<_> = all().collect();
        for (i, a) in all.iter().enumerate() {
            assert!(all[i + 1..].iter().all(|b| b.name != a.name), "{}", a.name);
            assert_eq!(a.sha256.len(), 64, "{}", a.name);
            assert!(a.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(a.url.starts_with(RELEASES) && a.size > 0, "{}", a.name);
            assert_eq!(a.kind == ModelKind::Tts, a.voice().is_some(), "{}", a.name);
        }
        // A spoken name must select exactly one voice of its language.
        for locale in [Locale::Ru, Locale::En] {
            for voice in voices(locale) {
                for alias in voice.voice().unwrap().aliases {
                    assert_eq!(voice_named(alias, Some(locale)).unwrap().name, voice.name);
                }
            }
            for kind in [ModelKind::Vad, ModelKind::Stt, ModelKind::Tts] {
                let spec = find(default_for(kind, locale)).unwrap();
                assert_eq!(spec.kind, kind);
                assert!(spec.locale.is_none_or(|l| l == locale));
            }
        }
        assert_eq!(voice_named("Ирины", None).unwrap().name, "piper-ru-irina");
    }
}
