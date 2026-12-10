//! sherpa-onnx adapters for the engine ports, and loading them all.

pub mod stt;
pub mod tts;
pub mod vad;

use crate::application::engines::Engines;
use crate::application::permits::Permits;
use crate::domain::catalog::Layout;
use crate::domain::ports::{Recognizer, Synthesizer};
use crate::domain::settings::Settings;
use crate::infrastructure::models::store::ModelStore;
use std::collections::HashMap;
use std::sync::Arc;
use stt::ZipformerRecognizer;
use tts::PiperVoice;
use vad::SileroFactory;

/// Loads the VAD, every configured recognizer and voice. Fails with the
/// download command to run when a model is missing.
pub fn load_engines(settings: &Settings, store: &ModelStore) -> anyhow::Result<Engines> {
    for spec in settings.models() {
        if !store.is_installed(spec) {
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
        let Layout::Transducer(files) = &spec.layout else {
            anyhow::bail!("{} is not a transducer", spec.name);
        };
        let recognizer = ZipformerRecognizer::load(
            &store.dir(spec),
            files,
            settings.stt_threads,
            permits.clone(),
        )
        .map_err(anyhow::Error::msg)?;
        stt.insert(*locale, Arc::new(recognizer));
    }
    let mut tts: HashMap<_, Arc<dyn Synthesizer>> = HashMap::new();
    for (locale, spec) in &settings.tts {
        let Layout::Voice(files) = &spec.layout else {
            anyhow::bail!("{} is not a voice", spec.name);
        };
        let voice = PiperVoice::load(&store.dir(spec), files, settings.tts_threads)
            .map_err(anyhow::Error::msg)?;
        tts.insert(*locale, Arc::new(voice));
    }
    Ok(Engines {
        vad: Arc::new(vad),
        stt,
        tts,
        default_locale: settings.default_locale,
        max_streams: settings.max_streams,
    })
}
