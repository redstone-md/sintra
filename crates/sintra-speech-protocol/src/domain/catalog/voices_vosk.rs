//! The five speakers of Vosk TTS `vosk-model-tts-ru-0.7-multi` (Alpha
//! Cephei, Apache-2.0): a VITS network at 22.05 kHz with its own Russian
//! dictionary, which reads `+` before a stressed vowel, so the text
//! front-end's stress reaches it. One download and one loaded network
//! serve every speaker.
//!
//! Gains as in `voices.rs`, measured on the eight listening-pack sentences
//! (docs/speech.md). RTF 0.05-0.07 on 4 threads of the x86 test host, 0.095
//! on 2 threads against 0.075 for Piper `medium`.
//!
//! 0.7 is the newest Vosk model without a BERT encoder: 0.9 adds a 626 MB
//! ruBERT, runs 3-4 times slower and scored lower (UTMOS22 2.4-3.2 against
//! 3.1-3.5). The single-speaker 0.4 models duplicate these voices.

use super::{Gender, Layout, ModelKind, ModelSpec, Quality, VoiceFiles, VoiceInfo};
use sintra_shared::Locale;

use Gender::{Female, Male};

/// One speaker of the multi-speaker model.
macro_rules! vosk {
    ($name:literal, $speaker:literal, $label:literal, $gender:expr, $gain:literal) => {
        ModelSpec {
            name: $name,
            kind: ModelKind::Tts,
            locale: Some(Locale::Ru),
            url: "https://alphacephei.com/vosk/models/vosk-model-tts-ru-0.7-multi.zip",
            sha256: "5da7414fabad4df88ed2f3b930798506fe1fad40abdf1c742f7b05802d62de38",
            size: 135_298_234,
            dir: "vosk-model-tts-ru-0.7-multi",
            layout: Layout::Voice(
                VoiceFiles::Vosk { speaker: $speaker },
                VoiceInfo {
                    speaker: $label,
                    region: "RU",
                    gender: $gender,
                    quality: Quality::Medium,
                    aliases: &[],
                    commercial: true,
                    gain_db: $gain,
                    // Network and exception dictionary of the shared model,
                    // about 80 MB more than a Piper voice.
                    rss_mb: 180,
                },
            ),
            licence: "Apache-2.0",
        }
    };
}

/// The speakers, by the speaker id of the network.
pub(super) const VOICES: &[ModelSpec] = &[
    vosk!("vosk-ru-f1", 0, "Vosk F1", Female, 1.5),
    vosk!("vosk-ru-f2", 1, "Vosk F2", Female, 0.9),
    vosk!("vosk-ru-f3", 2, "Vosk F3", Female, 0.5),
    vosk!("vosk-ru-m1", 3, "Vosk M1", Male, 1.9),
    vosk!("vosk-ru-m2", 4, "Vosk M2", Male, 1.5),
];
