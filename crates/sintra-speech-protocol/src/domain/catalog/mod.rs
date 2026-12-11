//! Models Sintra knows how to download, with pinned checksums.
//!
//! Archives come from the official k2-fsa/sherpa-onnx GitHub releases, the
//! Vosk voices from Alpha Cephei and the stress models from a pinned
//! Hugging Face revision. The SHA-256 of each download is pinned here, so a replaced or corrupted download
//! is refused rather than loaded into ONNX Runtime. The catalog is shared by
//! the engine, which downloads and loads models, and the core, which names
//! voices to people and checks what is installed.

mod defaults;
mod models;
mod piper;
mod second_pass;
mod spec;
mod stress;
mod voice_info;
mod voices;
mod voices_hq;
mod voices_vosk;

pub use defaults::default_for;
pub use spec::{
    Layout, ModelKind, ModelSpec, OfflineFiles, RemoteFile, TransducerFiles, VoiceFiles,
};
pub use voice_info::{Gender, Quality, VoiceInfo};
pub use voices::sample_text;

use sintra_shared::Locale;

/// Manifest file the engine writes into a model directory once a model is
/// fully installed; its presence means "installed".
pub const MANIFEST: &str = ".sintra-model.json";

/// Every voice, the medium Piper voices first.
fn all_voices() -> impl Iterator<Item = &'static ModelSpec> {
    voices::VOICES
        .iter()
        .chain(voices_vosk::VOICES)
        .chain(voices_hq::VOICES)
}

/// Every known model: the VAD and recognizers, the stress models, then the
/// voices.
pub fn all() -> impl Iterator<Item = &'static ModelSpec> {
    models::MODELS
        .iter()
        .chain(second_pass::MODELS)
        .chain(stress::MODELS)
        .chain(all_voices())
}

/// Looks a model up by name.
pub fn find(name: &str) -> Option<&'static ModelSpec> {
    all().find(|m| m.name == name)
}

/// The voices of a language, in catalog order.
pub fn voices(locale: Locale) -> impl Iterator<Item = &'static ModelSpec> {
    all_voices().filter(move |m| m.locale == Some(locale))
}

/// The voice a phrase names: a catalog name, a speaker name or one of its
/// spoken forms ("ирины", "Irina"), case-insensitive. `locale` limits the
/// search to one language.
pub fn voice_named(name: &str, locale: Option<Locale>) -> Option<&'static ModelSpec> {
    let name = name.trim().to_lowercase();
    all_voices()
        .filter(|m| locale.is_none_or(|l| m.locale == Some(l)))
        .find(|m| {
            m.name == name
                || m.voice().is_some_and(|v| {
                    v.speaker.to_lowercase() == name || v.aliases.contains(&name.as_str())
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The only hosts models are fetched from.
    const SOURCES: [&str; 3] = [
        "https://github.com/k2-fsa/sherpa-onnx/releases/download/",
        "https://alphacephei.com/vosk/models/",
        "https://huggingface.co/ruaccent/accentuator/",
    ];

    #[test]
    fn names_aliases_and_hashes_are_sound() {
        let all: Vec<_> = all().collect();
        for (i, a) in all.iter().enumerate() {
            assert!(all[i + 1..].iter().all(|b| b.name != a.name), "{}", a.name);
            assert_eq!(a.sha256.len(), 64, "{}", a.name);
            assert!(a.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
            let source = |url: &str| SOURCES.iter().any(|s| url.starts_with(s));
            assert!(source(a.url) && a.size > 0, "{}", a.name);
            if let Layout::Files(files) = a.layout {
                assert!(files.iter().all(|f| source(f.url) && f.sha256.len() == 64));
                assert_eq!(files.iter().map(|f| f.size).sum::<u64>(), a.size);
            }
            assert_eq!(a.kind == ModelKind::Tts, a.voice().is_some(), "{}", a.name);
            // Models that share a directory are speakers of one archive.
            for b in all[i + 1..].iter().filter(|b| b.dir == a.dir) {
                assert_eq!((a.url, a.sha256, a.size), (b.url, b.sha256, b.size));
            }
        }
        // A spoken name must select exactly one voice of its language.
        for locale in [Locale::Ru, Locale::En] {
            for voice in voices(locale) {
                for alias in voice.voice().unwrap().aliases {
                    assert_eq!(voice_named(alias, Some(locale)).unwrap().name, voice.name);
                }
            }
        }
        assert_eq!(voice_named("Ирины", None).unwrap().name, "piper-ru-irina");
    }
}
