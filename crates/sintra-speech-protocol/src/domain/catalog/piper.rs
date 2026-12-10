//! Building blocks for Piper voice entries: the archive layout every
//! sherpa-onnx Piper release shares, and the per-voice description.

use super::{Gender, Quality, VoiceInfo};

/// A medium-quality voice; `low` adjusts it.
pub(super) const fn info(
    speaker: &'static str,
    region: &'static str,
    gender: Gender,
    aliases: &'static [&'static str],
    commercial: bool,
    gain_db: f32,
) -> VoiceInfo {
    VoiceInfo {
        speaker,
        region,
        gender,
        quality: Quality::Medium,
        aliases,
        commercial,
        gain_db,
        // Every medium voice has the same network: about 90-100 MB more
        // in a running engine on x86, measured with `probe --voice`.
        rss_mb: 95,
    }
}

pub(super) const fn low(mut voice: VoiceInfo) -> VoiceInfo {
    voice.quality = Quality::Low;
    // A low voice's network is about a quarter of a medium one's.
    voice.rss_mb = 70;
    voice
}

pub(super) const fn high(mut voice: VoiceInfo) -> VoiceInfo {
    voice.quality = Quality::High;
    // Measured with `say` on x86: 140-160 MB above the process baseline.
    voice.rss_mb = 150;
    voice
}

/// A Piper voice archive from the sherpa-onnx `tts-models` release; `$stem`
/// names both the archive and the network file inside it.
macro_rules! piper {
    ($name:literal, $locale:ident, $stem:literal, $sha:literal, $size:literal, $licence:literal, $info:expr) => {
        $crate::domain::catalog::ModelSpec {
            name: $name,
            kind: $crate::domain::catalog::ModelKind::Tts,
            locale: Some(sintra_shared::Locale::$locale),
            url: concat!(
                "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/vits-piper-",
                $stem,
                ".tar.bz2"
            ),
            sha256: $sha,
            size: $size,
            dir: concat!("vits-piper-", $stem),
            layout: $crate::domain::catalog::Layout::Voice(
                $crate::domain::catalog::VoiceFiles::Piper {
                    model: concat!($stem, ".onnx"),
                    tokens: "tokens.txt",
                    data_dir: "espeak-ng-data",
                },
                $info,
            ),
            licence: $licence,
        }
    };
}

pub(super) use piper;
