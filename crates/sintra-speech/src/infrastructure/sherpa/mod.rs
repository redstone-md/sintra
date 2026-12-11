//! sherpa-onnx adapters for the engine ports, and loading them all.

pub mod hotwords;
pub mod offline;
pub mod recognizers;
pub mod stt;
pub mod supertonic;
pub mod tts;
pub mod vad;
pub mod voices;

use crate::application::engines::Engines;
use crate::application::frontend::TextFrontend;
use crate::application::permits::Permits;
use crate::application::voice_bank::VoiceBank;
use crate::domain::catalog::Layout;
use crate::domain::ports::{Recognizer, Transcriber};
use crate::domain::settings::Settings;
use crate::domain::text::Accentuator;
use crate::infrastructure::accent::RuAccent;
use crate::infrastructure::models::store::ModelStore;
pub use recognizers::{load_recognizer, load_second_pass};
use std::collections::HashMap;
use std::sync::Arc;
use vad::SileroFactory;
use voices::SherpaVoiceLoader;

/// Loads the VAD, every configured recognizer and voice. Fails with the
/// download command to run when a model is missing; a second-pass model the
/// profile enabled by default is skipped with a warning instead.
pub fn load_engines(settings: &Settings, store: &ModelStore) -> anyhow::Result<Engines> {
    for spec in settings.models() {
        let optional = settings
            .second_pass
            .iter()
            .any(|(_, s)| s.name == spec.name)
            && !settings.second_pass_required
            // Installs from before the stress models speak without them.
            || settings.stress.is_some_and(|s| s.name == spec.name);
        if !store.is_installed(spec) && !optional {
            anyhow::bail!(
                "model {} is not installed in {}; run `sintra-speech models download`",
                spec.name,
                store.root().display()
            );
        }
    }
    let Layout::Single(vad_file) = settings.vad.layout else {
        anyhow::bail!("{} is not a single-file VAD model", settings.vad.name);
    };
    let vad = SileroFactory::new(store.dir(settings.vad).join(vad_file), settings.end_of_turn);
    let permits = Arc::new(Permits::new(settings.max_decoders));
    let mut stt: HashMap<_, Arc<dyn Recognizer>> = HashMap::new();
    for (locale, spec) in &settings.stt {
        let recognizer = load_recognizer(
            settings,
            store,
            *locale,
            spec,
            settings.stt_threads,
            permits.clone(),
        )?;
        stt.insert(*locale, Arc::new(recognizer));
    }
    let mut second_pass: HashMap<_, Arc<dyn Transcriber>> = HashMap::new();
    for (locale, spec) in &settings.second_pass {
        if !store.is_installed(spec) {
            tracing::warn!(
                model = spec.name,
                "second-pass model not installed; final transcripts come from the streaming \
                 model. Run `sintra-speech models download` to install it"
            );
            continue;
        }
        let transcriber = load_second_pass(settings, store, *locale, spec, permits.clone())?;
        second_pass.insert(*locale, Arc::new(transcriber));
    }
    let tts = voice_bank(settings, store, settings.tts_threads);
    tts.preload().map_err(anyhow::Error::msg)?;
    Ok(Engines {
        vad: Arc::new(vad),
        stt,
        second_pass,
        tts,
        default_locale: settings.default_locale,
        max_streams: settings.max_streams,
    })
}

/// The configured voices over the model directory, with the text
/// front-end. Voices load on first use; the stress models load now.
pub fn voice_bank(settings: &Settings, store: &ModelStore, threads: usize) -> VoiceBank {
    VoiceBank::new(
        settings.tts.iter().copied().collect(),
        settings.default_locale,
        settings.voices,
        Box::new(SherpaVoiceLoader::new(store.clone(), threads)),
    )
    .with_frontend(TextFrontend::new(accentuator(settings, store)))
}

/// RUAccent, when it is configured and installed. Without it Russian text
/// is still normalised; Vosk falls back to its own dictionary stress.
fn accentuator(settings: &Settings, store: &ModelStore) -> Option<Arc<dyn Accentuator>> {
    let spec = settings.stress?;
    if !store.is_installed(spec) {
        tracing::warn!(
            model = spec.name,
            "stress models not installed; Russian voices read without ё and stress marks. \
             Run `sintra-speech models download`"
        );
        return None;
    }
    let started = std::time::Instant::now();
    match RuAccent::load(&store.dir(spec)) {
        Ok(accent) => {
            tracing::info!(
                model = spec.name,
                ms = started.elapsed().as_millis() as u64,
                "stress models loaded"
            );
            Some(Arc::new(accent))
        }
        Err(error) => {
            tracing::warn!(model = spec.name, %error, "stress models failed to load");
            None
        }
    }
}
