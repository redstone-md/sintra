//! `sintra-speech voices list`.

use crate::domain::catalog::{self, Gender};
use crate::domain::settings::Settings;
use crate::infrastructure::models::store::ModelStore;
use sintra_shared::Locale;

/// Prints every voice; `*` marks a language's configured default and `!` a
/// dataset licence that does not allow commercial use or is unclear.
pub fn list(settings: &Settings) -> anyhow::Result<()> {
    let store = ModelStore::new(settings.models_dir.clone());
    println!("models dir: {}", store.root().display());
    for locale in [Locale::Ru, Locale::En] {
        for spec in catalog::voices(locale) {
            let Some(voice) = spec.voice() else {
                continue;
            };
            let default = settings.tts.iter().any(|(_, s)| s.name == spec.name);
            let state = if store.is_installed(spec) {
                "installed"
            } else {
                "-"
            };
            let gender = match voice.gender {
                Gender::Female => "female",
                Gender::Male => "male",
            };
            println!(
                "{} {:<26} {}-{:<2} {:<6} {:<22} {:>5.1} MB  {:<9} {}{}",
                if default { "*" } else { " " },
                spec.name,
                format!("{locale:?}").to_lowercase(),
                voice.region,
                gender,
                voice.speaker,
                spec.size as f64 / 1e6,
                state,
                if voice.commercial { "" } else { "! " },
                spec.licence
            );
        }
    }
    println!("download one with `sintra-speech models download <name>`");
    Ok(())
}
