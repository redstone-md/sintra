//! Voices that need a desktop or server CPU: Piper `high` voices and the
//! speakers of Supertonic 3.
//!
//! Supertonic 3 is one flow-matching model with ten speakers (F1-F5, M1-M5)
//! for 31 languages, Russian and English among them, at 44.1 kHz. It reads
//! text with its own frontend, so it needs no espeak-ng. Every speaker below
//! is the same download and directory; one loaded model serves them all.
//! Its weights are under OpenRAIL-M: commercial use is allowed, but the
//! licence forbids listed harmful uses, which pass on to anyone given them.
//!
//! First audio of a sentence on the 4-core Xeon test host (docs/speech.md):
//! Piper `high` 300-700 ms, Supertonic at 4 steps 440-800 ms, Piper
//! `medium` 80-150 ms. Gains as in `voices.rs`.

use super::piper::{high, info, piper};
use super::{Gender, ModelSpec, Quality, VoiceFiles, VoiceInfo};
use sintra_shared::Locale;

use Gender::{Female, Male};

/// One Supertonic speaker for one language.
macro_rules! supertonic {
    ($name:literal, $locale:ident, $speaker:literal, $label:literal, $gender:expr, $gain:literal) => {
        ModelSpec {
            name: $name,
            kind: super::ModelKind::Tts,
            locale: Some(Locale::$locale),
            url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/sherpa-onnx-supertonic-3-tts-int8-2026-05-11.tar.bz2",
            sha256: "82fa96f91c4ef8abaae3a14a3f4153facf88bed821d1f7331cec2700f432c427",
            size: 128_774_318,
            dir: "sherpa-onnx-supertonic-3-tts-int8-2026-05-11",
            layout: super::Layout::Voice(
                VoiceFiles::Supertonic { speaker: $speaker },
                VoiceInfo {
                    speaker: $label,
                    region: if matches!(Locale::$locale, Locale::Ru) { "RU" } else { "US" },
                    gender: $gender,
                    quality: Quality::High,
                    aliases: &[],
                    commercial: true,
                    gain_db: $gain,
                    // The shared model adds about 190 MB once; each speaker
                    // is counted in full, so the budget errs on the safe side.
                    rss_mb: 190,
                },
            ),
            licence: "OpenRAIL-M model (use restrictions), MIT code",
        }
    };
}

/// The voices of this file, Russian first.
pub(super) const VOICES: &[ModelSpec] = &[
    supertonic!("supertonic-ru-m1", Ru, 5, "Supertonic M1", Male, 1.5),
    supertonic!("supertonic-ru-m2", Ru, 6, "Supertonic M2", Male, -1.0),
    supertonic!("supertonic-ru-m3", Ru, 7, "Supertonic M3", Male, 0.4),
    supertonic!("supertonic-ru-m4", Ru, 8, "Supertonic M4", Male, 3.1),
    supertonic!("supertonic-ru-m5", Ru, 9, "Supertonic M5", Male, 1.7),
    supertonic!("supertonic-ru-f1", Ru, 0, "Supertonic F1", Female, 1.5),
    supertonic!("supertonic-ru-f2", Ru, 1, "Supertonic F2", Female, 2.7),
    supertonic!("supertonic-ru-f3", Ru, 2, "Supertonic F3", Female, -0.4),
    supertonic!("supertonic-ru-f4", Ru, 3, "Supertonic F4", Female, 1.7),
    supertonic!("supertonic-ru-f5", Ru, 4, "Supertonic F5", Female, 2.6),
    supertonic!("supertonic-en-f1", En, 0, "Supertonic F1", Female, 1.6),
    supertonic!("supertonic-en-f2", En, 1, "Supertonic F2", Female, 1.3),
    supertonic!("supertonic-en-f3", En, 2, "Supertonic F3", Female, 3.3),
    supertonic!("supertonic-en-f4", En, 3, "Supertonic F4", Female, 3.1),
    supertonic!("supertonic-en-f5", En, 4, "Supertonic F5", Female, 4.0),
    supertonic!("supertonic-en-m1", En, 5, "Supertonic M1", Male, 2.9),
    supertonic!("supertonic-en-m2", En, 6, "Supertonic M2", Male, 2.3),
    supertonic!("supertonic-en-m3", En, 7, "Supertonic M3", Male, 2.2),
    supertonic!("supertonic-en-m4", En, 8, "Supertonic M4", Male, 3.8),
    supertonic!("supertonic-en-m5", En, 9, "Supertonic M5", Male, 3.0),
    piper!(
        "piper-en-ljspeech-high",
        En,
        "en_US-ljspeech-high",
        "00c6408d2409050312193b0d40ae07fde28af7d3d45a56efcc55440db516b935",
        115_817_679,
        "MIT voice, public-domain dataset",
        high(info(
            "Linda (high)",
            "US",
            Female,
            &["linda high"],
            true,
            1.7
        ))
    ),
    piper!(
        "piper-en-gb-cori-high",
        En,
        "en_GB-cori-high",
        "42922f07738fcde2e49eed4e959635692f73b933de35a6b7c1010162ff566292",
        115_574_061,
        "MIT voice, public domain (LibriVox)",
        high(info("Cori (high)", "GB", Female, &["cori high"], true, 5.5))
    ),
    piper!(
        "piper-en-libritts-high",
        En,
        "en_US-libritts-high",
        "d9d35056703fd38ed38e95c202a50f603fefdc8a92a7b6332c4f1a41616eac72",
        131_033_598,
        "MIT voice, CC BY 4.0 dataset (LibriTTS, speaker 0)",
        high(info(
            "LibriTTS (high)",
            "US",
            Female,
            &["libritts"],
            true,
            2.5
        ))
    ),
    piper!(
        "piper-en-ryan-high",
        En,
        "en_US-ryan-high",
        "6a71edf4d308b9cb2eaeadc8d1f3c6bf96120ecb7fe52c29a2b6e139c59760ed",
        115_630_708,
        "MIT voice, CC BY-NC-SA 4.0 dataset",
        high(info("Ryan (high)", "US", Male, &["ryan high"], false, -3.8))
    ),
    piper!(
        "piper-en-lessac-high",
        En,
        "en_US-lessac-high",
        "8619d204c7005866fe4f420181dfa79622af6a6222389f0b0818d2af31e0db0e",
        115_545_841,
        "MIT voice, Blizzard 2013 Lessac dataset (non-commercial)",
        high(info(
            "Lessac (high)",
            "US",
            Female,
            &["lessac high"],
            false,
            -4.2
        ))
    ),
];
