//! The loaded engines, shared by every connection.

use crate::domain::ports::{Recognizer, Synthesizer, VoiceDetectorFactory};
use sintra_shared::Locale;
use std::collections::HashMap;
use std::sync::Arc;

/// Loaded models: one VAD factory, a recognizer and a voice per language.
pub struct Engines {
    /// Creates a detector per stream.
    pub vad: Arc<dyn VoiceDetectorFactory>,
    /// Recognizers by language.
    pub stt: HashMap<Locale, Arc<dyn Recognizer>>,
    /// Voices by language.
    pub tts: HashMap<Locale, Arc<dyn Synthesizer>>,
    /// Language used when a stream or request names one that is not loaded.
    pub default_locale: Locale,
    /// Open input streams allowed per connection.
    pub max_streams: usize,
}

impl Engines {
    /// The language to use for a request: the asked one when it is loaded in
    /// `loaded`, otherwise the default.
    pub fn pick<T: ?Sized>(
        &self,
        loaded: &HashMap<Locale, Arc<T>>,
        asked: Option<Locale>,
    ) -> Locale {
        asked
            .filter(|l| loaded.contains_key(l))
            .unwrap_or(self.default_locale)
    }

    /// Loaded languages of a map, Russian first, for the handshake.
    pub fn locales<T: ?Sized>(loaded: &HashMap<Locale, Arc<T>>) -> Vec<Locale> {
        [Locale::Ru, Locale::En]
            .into_iter()
            .filter(|l| loaded.contains_key(l))
            .collect()
    }
}
