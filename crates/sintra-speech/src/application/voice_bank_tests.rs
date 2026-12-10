use super::{VoiceBank, VoiceLoader};
use crate::domain::catalog::{self, ModelSpec};
use crate::domain::ports::{ChunkSink, Synthesizer};
use crate::domain::settings::VoiceDefaults;
use sintra_shared::Locale;
use std::collections::HashMap;
use std::sync::Arc;

struct Silent;

impl Synthesizer for Silent {
    fn sample_rate(&self) -> u32 {
        22_050
    }

    fn speak(&self, _text: &str, _speed: f32, _sink: ChunkSink) -> Result<(), String> {
        Ok(())
    }
}

/// Every voice is installed except Ruslan.
struct Disk;

impl VoiceLoader for Disk {
    fn installed(&self, spec: &ModelSpec) -> bool {
        spec.name != "piper-ru-ruslan"
    }

    fn load(&self, _spec: &'static ModelSpec) -> Result<Arc<dyn Synthesizer>, String> {
        Ok(Arc::new(Silent))
    }
}

fn bank(locales: &[Locale]) -> VoiceBank {
    let defaults: HashMap<_, _> = locales
        .iter()
        .map(|&l| {
            let name =
                catalog::default_for(catalog::ModelKind::Tts, l, sintra_config::Profile::Pi4);
            (l, catalog::find(name).unwrap())
        })
        .collect();
    let style = VoiceDefaults {
        speed: 1.0,
        normalize: true,
        memory_mb: 256,
    };
    VoiceBank::new(defaults, Locale::Ru, style, Box::new(Disk))
}

fn resolved(bank: &VoiceBank, locale: Locale, requested: Option<&str>) -> &'static str {
    bank.resolve(locale, requested).unwrap().name
}

#[test]
fn a_chosen_voice_wins_and_anything_unusable_falls_back_to_the_default() {
    let both = bank(&[Locale::Ru, Locale::En]);
    let irina = Some("piper-ru-irina");
    assert_eq!(resolved(&both, Locale::Ru, irina), "piper-ru-irina");
    assert_eq!(resolved(&both, Locale::Ru, None), "piper-ru-dmitri");
    // Not installed, another language's voice, unknown: the locale default.
    assert_eq!(
        resolved(&both, Locale::Ru, Some("piper-ru-ruslan")),
        "piper-ru-dmitri"
    );
    assert_eq!(resolved(&both, Locale::En, irina), "piper-en-ljspeech");
    assert_eq!(
        resolved(&both, Locale::En, Some("nobody")),
        "piper-en-ljspeech"
    );
    // A language without a voice speaks with the default language's.
    let russian = bank(&[Locale::Ru]);
    assert_eq!(resolved(&russian, Locale::En, None), "piper-ru-dmitri");
    let voice = both.voice(Locale::Ru, irina, Some(9.0)).unwrap();
    assert_eq!(voice.speed, sintra_speech_protocol::MAX_SPEED);
    assert_eq!(both.loaded(), ["piper-ru-irina"]);
}
