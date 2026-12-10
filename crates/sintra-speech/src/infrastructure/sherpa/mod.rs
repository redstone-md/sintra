//! sherpa-onnx adapters for the engine ports, and loading them all.

pub mod hotwords;
pub mod stt;
pub mod tts;
pub mod vad;

use crate::application::engines::Engines;
use crate::application::permits::Permits;
use crate::application::voice_bank::{VoiceBank, VoiceLoader};
use crate::domain::catalog::{Layout, ModelSpec};
use crate::domain::ports::{Recognizer, Synthesizer};
use crate::domain::settings::Settings;
use crate::infrastructure::models::store::ModelStore;
use sintra_shared::Locale;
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
    let tts = voice_bank(settings, store, settings.tts_threads);
    tts.preload().map_err(anyhow::Error::msg)?;
    Ok(Engines {
        vad: Arc::new(vad),
        stt,
        tts,
        default_locale: settings.default_locale,
        max_streams: settings.max_streams,
    })
}

/// The configured voices over the model directory; nothing is loaded yet.
pub fn voice_bank(settings: &Settings, store: &ModelStore, threads: usize) -> VoiceBank {
    VoiceBank::new(
        settings.tts.iter().copied().collect(),
        settings.default_locale,
        settings.voices,
        Box::new(PiperLoader {
            store: store.clone(),
            threads,
        }),
    )
}

/// Loads Piper voices from the model directory.
struct PiperLoader {
    store: ModelStore,
    threads: usize,
}

impl VoiceLoader for PiperLoader {
    fn installed(&self, spec: &ModelSpec) -> bool {
        self.store.is_installed(spec)
    }

    fn load(&self, spec: &'static ModelSpec) -> Result<Arc<dyn Synthesizer>, String> {
        let Layout::Voice(files, _) = &spec.layout else {
            return Err(format!("{} is not a voice", spec.name));
        };
        Ok(Arc::new(PiperVoice::load(
            &self.store.dir(spec),
            files,
            self.threads,
        )?))
    }
}

/// Loads one recognizer, biased toward the assistant's name unless
/// `speech.name_boost` is 0.
pub fn load_recognizer(
    settings: &Settings,
    store: &ModelStore,
    locale: Locale,
    spec: &ModelSpec,
    threads: usize,
    permits: Arc<Permits>,
) -> anyhow::Result<ZipformerRecognizer> {
    let Layout::Transducer(files) = &spec.layout else {
        anyhow::bail!("{} is not a transducer", spec.name);
    };
    let dir = store.dir(spec);
    let hotwords = if settings.name_boost > 0.0 {
        hotwords::prepare(
            &dir.join(files.tokens),
            &settings.names,
            locale,
            &store.root().join(".cache"),
            spec.name,
        )?
    } else {
        None
    };
    ZipformerRecognizer::load(
        &dir,
        files,
        threads,
        hotwords.as_ref().map(|h| (h, settings.name_boost)),
        permits,
    )
    .map_err(anyhow::Error::msg)
}
