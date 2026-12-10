//! Loads voices of every engine from the model directory.

use crate::application::voice_bank::VoiceLoader;
use crate::domain::catalog::{Layout, ModelSpec, VoiceFiles};
use crate::domain::ports::Synthesizer;
use crate::infrastructure::models::store::ModelStore;
use crate::infrastructure::sherpa::supertonic::{SupertonicModel, SupertonicVoice};
use crate::infrastructure::sherpa::tts::PiperVoice;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError, Weak};

/// Loads Piper voices one network each, and Supertonic speakers over one
/// shared model that stays loaded while any of its speakers is.
pub struct SherpaVoiceLoader {
    store: ModelStore,
    threads: usize,
    shared: Mutex<HashMap<PathBuf, Weak<SupertonicModel>>>,
}

impl SherpaVoiceLoader {
    /// A loader over the model directory with `threads` ONNX threads per voice.
    pub fn new(store: ModelStore, threads: usize) -> Self {
        Self {
            store,
            threads,
            shared: Mutex::default(),
        }
    }

    fn supertonic(&self, spec: &ModelSpec) -> Result<Arc<SupertonicModel>, String> {
        let dir = self.store.dir(spec);
        let mut shared = self.shared.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(model) = shared.get(&dir).and_then(Weak::upgrade) {
            return Ok(model);
        }
        let model = SupertonicModel::load(&dir, self.threads)?;
        shared.insert(dir, Arc::downgrade(&model));
        Ok(model)
    }
}

impl VoiceLoader for SherpaVoiceLoader {
    fn installed(&self, spec: &ModelSpec) -> bool {
        self.store.is_installed(spec)
    }

    fn load(&self, spec: &'static ModelSpec) -> Result<Arc<dyn Synthesizer>, String> {
        let Layout::Voice(files, _) = &spec.layout else {
            return Err(format!("{} is not a voice", spec.name));
        };
        match files {
            VoiceFiles::Piper { .. } => Ok(Arc::new(PiperVoice::load(
                &self.store.dir(spec),
                files,
                self.threads,
            )?)),
            VoiceFiles::Supertonic { speaker } => {
                let locale = spec
                    .locale
                    .ok_or_else(|| format!("{} names no language", spec.name))?;
                let model = self.supertonic(spec)?;
                Ok(Arc::new(SupertonicVoice::new(model, *speaker, locale)))
            }
        }
    }
}
