//! The loaded engines, shared by every connection.

use crate::application::voice_bank::VoiceBank;
use crate::domain::ports::{Recognizer, Transcriber, VoiceDetectorFactory};
use sintra_shared::Locale;
use std::collections::HashMap;
use std::sync::Arc;

/// Loaded models: one VAD factory, recognizers per language and the voices.
pub struct Engines {
    /// Creates a detector per stream.
    pub vad: Arc<dyn VoiceDetectorFactory>,
    /// Recognizers by language.
    pub stt: HashMap<Locale, Arc<dyn Recognizer>>,
    /// Second-pass recognizers by language; a language without one keeps
    /// the streaming final.
    pub second_pass: HashMap<Locale, Arc<dyn Transcriber>>,
    /// Voices, loaded on demand.
    pub tts: VoiceBank,
    /// Language used when a stream or request names one that is not loaded.
    pub default_locale: Locale,
    /// Open input streams allowed per connection.
    pub max_streams: usize,
}

impl Engines {
    /// The language to use for a stream: the asked one when it has a
    /// recognizer, otherwise the default.
    pub fn pick(&self, asked: Option<Locale>) -> Locale {
        asked
            .filter(|l| self.stt.contains_key(l))
            .unwrap_or(self.default_locale)
    }

    /// Languages with a recognizer, Russian first, for the handshake.
    pub fn stt_locales(&self) -> Vec<Locale> {
        [Locale::Ru, Locale::En]
            .into_iter()
            .filter(|l| self.stt.contains_key(l))
            .collect()
    }
}
