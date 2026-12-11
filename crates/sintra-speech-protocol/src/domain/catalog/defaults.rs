//! Which model each profile uses when `sintra.toml` names none.

use super::spec::ModelKind;
use sintra_config::Profile;
use sintra_shared::Locale;

/// The model used for a language and profile when `sintra.toml` names none.
///
/// `pi4` and `pi5` keep the small streaming models and Piper voices that run
/// in real time on a Pi 4. `desktop` adds the second pass. `server` also
/// takes the larger English recognizers and the Supertonic voices: measured
/// in docs/speech.md, they cut word errors by half and more but need several
/// fast cores. `auto` is resolved before this is asked; unresolved, it gets
/// the `pi4` models.
pub fn default_for(kind: ModelKind, locale: Locale, profile: Profile) -> &'static str {
    let accurate = profile.accurate_models();
    match (kind, locale) {
        (ModelKind::Vad, _) => "silero-vad",
        // No larger streaming Russian model exists for sherpa-onnx; T-one
        // (streaming CTC) measured 40% WER on the test phrases against 22%.
        (ModelKind::Stt, Locale::Ru) => "zipformer-ru-small",
        (ModelKind::Stt, Locale::En) if accurate => "zipformer-en-large",
        (ModelKind::Stt, Locale::En) => "zipformer-en-20m",
        (ModelKind::SecondPass, Locale::Ru) => "gigaam-v3-ru",
        (ModelKind::SecondPass, Locale::En) if accurate => "parakeet-tdt-0.6b-v3",
        (ModelKind::SecondPass, Locale::En) => "parakeet-tdt-110m-en",
        // The best-scored voices of docs/speech.md#voices: Supertonic F3 for
        // Russian, F1 for English; on a Pi the CC0 Denis and the
        // public-domain Kristin, both clearer than Dmitri and Linda.
        (ModelKind::Tts, Locale::Ru) if accurate => "supertonic-ru-f3",
        (ModelKind::Tts, Locale::Ru) => "piper-ru-denis",
        (ModelKind::Tts, Locale::En) if accurate => "supertonic-en-f1",
        (ModelKind::Tts, Locale::En) => "piper-en-kristin",
    }
}

#[cfg(test)]
mod tests {
    use super::default_for;
    use crate::catalog::{ModelKind, find};
    use sintra_config::Profile;
    use sintra_shared::Locale;

    #[test]
    fn every_profile_default_exists_with_its_kind_and_language() {
        let kinds = [
            ModelKind::Vad,
            ModelKind::Stt,
            ModelKind::SecondPass,
            ModelKind::Tts,
        ];
        for profile in Profile::ALL {
            for locale in [Locale::Ru, Locale::En] {
                for kind in kinds {
                    let spec = find(default_for(kind, locale, profile)).unwrap();
                    assert_eq!(spec.kind, kind);
                    assert!(spec.locale.is_none_or(|l| l == locale));
                }
            }
        }
        let server = |kind| default_for(kind, Locale::En, Profile::Server);
        assert_eq!(server(ModelKind::SecondPass), "parakeet-tdt-0.6b-v3");
        assert_eq!(
            default_for(ModelKind::Tts, Locale::Ru, Profile::Pi4),
            "piper-ru-denis"
        );
    }
}
