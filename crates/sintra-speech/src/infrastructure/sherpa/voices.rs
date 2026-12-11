//! Loads voices of every engine from the model directory.

use crate::application::voice_bank::VoiceLoader;
use crate::domain::catalog::{Layout, ModelSpec, VoiceFiles};
use crate::domain::ports::Synthesizer;
use crate::infrastructure::models::store::ModelStore;
use crate::infrastructure::sherpa::supertonic::{SupertonicModel, SupertonicVoice};
use crate::infrastructure::sherpa::tts::PiperVoice;
use crate::infrastructure::vosk::{VoskModel, VoskVoice};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, Weak};

/// Multi-speaker models by directory, loaded while any speaker is in use.
struct Shared<T> {
    models: Mutex<HashMap<PathBuf, Weak<T>>>,
}

impl<T> Default for Shared<T> {
    fn default() -> Self {
        Self {
            models: Mutex::default(),
        }
    }
}

impl<T> Shared<T> {
    fn get(
        &self,
        dir: PathBuf,
        load: impl FnOnce(&Path) -> Result<Arc<T>, String>,
    ) -> Result<Arc<T>, String> {
        let mut models = self.models.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(model) = models.get(&dir).and_then(Weak::upgrade) {
            return Ok(model);
        }
        let model = load(&dir)?;
        models.insert(dir, Arc::downgrade(&model));
        Ok(model)
    }
}

/// Loads Piper voices one network each, and Supertonic and Vosk speakers
/// over one shared model per directory.
pub struct SherpaVoiceLoader {
    store: ModelStore,
    threads: usize,
    supertonic: Shared<SupertonicModel>,
    vosk: Shared<VoskModel>,
}

impl SherpaVoiceLoader {
    /// A loader over the model directory with `threads` ONNX threads per voice.
    pub fn new(store: ModelStore, threads: usize) -> Self {
        Self {
            store,
            threads,
            supertonic: Shared::default(),
            vosk: Shared::default(),
        }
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
                let model = self.supertonic.get(self.store.dir(spec), |dir| {
                    SupertonicModel::load(dir, self.threads)
                })?;
                Ok(Arc::new(SupertonicVoice::new(model, *speaker, locale)))
            }
            VoiceFiles::Vosk { speaker } => {
                let model = self.vosk.get(self.store.dir(spec), |dir| {
                    VoskModel::load(dir, self.threads)
                })?;
                Ok(Arc::new(VoskVoice::new(model, *speaker)))
            }
        }
    }
}
