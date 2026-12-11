//! Which voice speaks a request, and loading voices on demand.
//!
//! The default voice of each language is loaded at start. Other voices load
//! the first time a request names them and stay in a [`VoiceCache`] bounded
//! by `[speech] tts_memory_mb`. A voice that is unknown, for another
//! language or not installed is replaced by the language's default, with a
//! warning that says how to install it, so a reply is never lost to a
//! preference.

use crate::application::frontend::TextFrontend;
use crate::domain::catalog::{self, ModelSpec};
use crate::domain::polish::polish;
use crate::domain::ports::{ChunkSink, Synthesizer};
use crate::domain::settings::VoiceDefaults;
use crate::domain::voice_cache::VoiceCache;
use sintra_shared::Locale;
use sintra_speech_protocol::{MAX_SPEED, MIN_SPEED};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// Loads voices from disk; the sherpa-onnx adapter in production.
pub trait VoiceLoader: Send + Sync {
    /// Whether the voice's files are installed.
    fn installed(&self, spec: &ModelSpec) -> bool;
    /// Loads the voice.
    fn load(&self, spec: &'static ModelSpec) -> Result<Arc<dyn Synthesizer>, String>;
}

/// A voice ready to speak one request.
pub struct Voice {
    /// Which voice it is.
    pub spec: &'static ModelSpec,
    /// The loaded network.
    pub synthesizer: Arc<dyn Synthesizer>,
    /// Linear gain to apply to its samples.
    pub gain: f32,
    /// Speaking rate as a factor of normal.
    pub speed: f32,
    /// Rewrites the text the way the voice should read it.
    pub frontend: TextFrontend,
}

impl Voice {
    /// The text the voice is given for `text`.
    pub fn prepare(&self, text: &str) -> String {
        self.frontend
            .prepare(text, self.spec.locale, self.synthesizer.stress())
    }

    /// Speaks `text` at the voice's speed and gain, each sentence trimmed
    /// of long silences and limited below full scale.
    pub fn speak(&self, text: &str, mut sink: ChunkSink) -> Result<(), String> {
        let (gain, rate) = (self.gain, self.synthesizer.sample_rate());
        let polished: ChunkSink =
            Box::new(move |samples: &[f32]| sink(&polish(samples, gain, rate)));
        let prepared = self.prepare(text);
        if prepared.trim().is_empty() {
            return Ok(());
        }
        self.synthesizer.speak(&prepared, self.speed, polished)
    }
}

/// Stands in for disk when a command loads no voices.
struct NoVoices;

impl VoiceLoader for NoVoices {
    fn installed(&self, _spec: &ModelSpec) -> bool {
        false
    }

    fn load(&self, spec: &'static ModelSpec) -> Result<Arc<dyn Synthesizer>, String> {
        Err(format!("{} is not loaded here", spec.name))
    }
}

/// The configured voices and the cache of loaded ones.
pub struct VoiceBank {
    defaults: HashMap<Locale, &'static ModelSpec>,
    default_locale: Locale,
    style: VoiceDefaults,
    loader: Box<dyn VoiceLoader>,
    cache: Mutex<VoiceCache<dyn Synthesizer>>,
    frontend: TextFrontend,
}

impl VoiceBank {
    /// A bank over the default voice of each loaded language.
    pub fn new(
        defaults: HashMap<Locale, &'static ModelSpec>,
        default_locale: Locale,
        style: VoiceDefaults,
        loader: Box<dyn VoiceLoader>,
    ) -> Self {
        Self {
            defaults,
            default_locale,
            cache: Mutex::new(VoiceCache::new(style.memory_mb)),
            style,
            loader,
            frontend: TextFrontend::default(),
        }
    }

    /// The text front-end of every voice.
    pub fn frontend(&self) -> &TextFrontend {
        &self.frontend
    }

    /// The bank with `frontend` preparing every voice's text.
    pub fn with_frontend(mut self, frontend: TextFrontend) -> Self {
        self.frontend = frontend;
        self
    }

    /// A bank without voices, for commands that only recognize.
    pub fn none(default_locale: Locale) -> Self {
        let style = VoiceDefaults {
            speed: 1.0,
            normalize: false,
            memory_mb: 0,
        };
        Self::new(HashMap::new(), default_locale, style, Box::new(NoVoices))
    }

    /// Loads every default voice, so the first reply does not wait.
    pub fn preload(&self) -> Result<(), String> {
        for spec in self.defaults.values() {
            self.load(spec)?;
        }
        Ok(())
    }

    /// Languages with a voice, Russian first.
    pub fn locales(&self) -> Vec<Locale> {
        [Locale::Ru, Locale::En]
            .into_iter()
            .filter(|l| self.defaults.contains_key(l))
            .collect()
    }

    /// The voice for a request: the requested one when it is a voice of the
    /// request's language and installed, else that language's default, else
    /// the default language's. `None` when no language has a voice.
    pub fn resolve(&self, locale: Locale, requested: Option<&str>) -> Option<&'static ModelSpec> {
        let fallback = self
            .defaults
            .get(&locale)
            .or_else(|| self.defaults.get(&self.default_locale))
            .copied();
        let Some(name) = requested else {
            return fallback;
        };
        match catalog::find(name) {
            Some(spec) if spec.voice().is_some() && spec.locale == Some(locale) => {
                if self.loader.installed(spec) {
                    return Some(spec);
                }
                tracing::warn!(
                    voice = name,
                    "voice is not installed; run `sintra-speech models download {name}`; using the default"
                );
            }
            _ => tracing::warn!(
                voice = name,
                ?locale,
                "no such voice for this language; using the default"
            ),
        }
        fallback
    }

    /// The loaded voice for a request, with its gain and speed.
    pub fn voice(
        &self,
        locale: Locale,
        requested: Option<&str>,
        speed: Option<f32>,
    ) -> Result<Voice, String> {
        let spec = self
            .resolve(locale, requested)
            .ok_or_else(|| "no voice is loaded".to_string())?;
        let info = spec
            .voice()
            .ok_or_else(|| format!("{} is not a voice", spec.name))?;
        let gain = if self.style.normalize {
            10f32.powf(info.gain_db / 20.0)
        } else {
            1.0
        };
        Ok(Voice {
            spec,
            synthesizer: self.load(spec)?,
            gain,
            speed: speed
                .filter(|s| s.is_finite())
                .unwrap_or(self.style.speed)
                .clamp(MIN_SPEED, MAX_SPEED),
            frontend: self.frontend.clone(),
        })
    }

    /// Names of the loaded voices, least recently used first.
    pub fn loaded(&self) -> Vec<&'static str> {
        self.lock().loaded()
    }

    /// Loads a voice through the cache. Loading holds the lock: two
    /// requests for a new voice must not load it twice into scarce memory.
    fn load(&self, spec: &'static ModelSpec) -> Result<Arc<dyn Synthesizer>, String> {
        let mut cache = self.lock();
        if let Some(voice) = cache.get(spec.name) {
            return Ok(voice);
        }
        let cost = spec.voice().map_or(0, |v| v.rss_mb);
        let voice = self.loader.load(spec)?;
        for name in cache.insert(spec.name, cost, voice.clone()) {
            tracing::info!(
                voice = name,
                "voice unloaded to stay within speech.tts_memory_mb"
            );
        }
        tracing::info!(voice = spec.name, used_mb = cache.used_mb(), "voice loaded");
        Ok(voice)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, VoiceCache<dyn Synthesizer>> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "voice_bank_tests.rs"]
mod tests;
