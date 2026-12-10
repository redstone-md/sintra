//! The `[speech]` section: the local speech process `sintra-speech`.

use serde::{Deserialize, Serialize};
use sintra_shared::Locale;
use std::net::SocketAddr;
use std::path::PathBuf;

/// Model names per language. Unset entries fall back to the profile's defaults.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LocaleModels {
    /// Model for Russian.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ru: Option<String>,
    /// Model for English.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl LocaleModels {
    /// The configured name for a language, if any.
    pub fn get(&self, locale: Locale) -> Option<&str> {
        match locale {
            Locale::Ru => self.ru.as_deref(),
            Locale::En => self.en.as_deref(),
        }
    }
}

/// The `[speech]` section. Read by both `sintra` and `sintra-speech`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SpeechConfig {
    /// Unix socket `sintra-speech` listens on; relative paths are beside the config.
    #[serde(default = "default_socket")]
    pub socket: PathBuf,
    /// Optional TCP address, for a speech process on another machine in the LAN.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tcp: Option<SocketAddr>,
    /// Where models live [default: `$XDG_DATA_HOME/sintra/models`, else
    /// `~/.local/share/sintra/models`]; relative paths are beside the config.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models_dir: Option<PathBuf>,
    /// Languages loaded at start. Each costs one STT and one TTS model in RAM.
    #[serde(default = "default_locales")]
    pub locales: Vec<Locale>,
    /// Language of a stream whose speaker's language is not known.
    #[serde(default = "default_locale")]
    pub default_locale: Locale,
    /// Recognition model per language.
    #[serde(default)]
    pub stt: LocaleModels,
    /// Voice per language.
    #[serde(default)]
    pub tts: LocaleModels,
    /// ONNX threads per recognition stream [default: from the profile].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stt_threads: Option<usize>,
    /// ONNX threads for synthesis [default: from the profile].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tts_threads: Option<usize>,
    /// Silence that ends a turn, in milliseconds (100-3000).
    #[serde(default = "default_end_of_turn")]
    pub end_of_turn_ms: u32,
    /// How strongly recognition favors the assistant's name (`[voice]
    /// names`), 0-20; 0 turns the boost off. Small models mishear a rare
    /// name, and addressing depends on it; above about 6 the bias starts
    /// to replace ordinary words with the name's first syllable.
    #[serde(default = "default_name_boost")]
    pub name_boost: u8,
    /// Whether `sintra serve` starts and restarts `sintra-speech` itself.
    /// Off when the engine runs as its own service or on another machine.
    #[serde(default = "default_spawn")]
    pub spawn: bool,
    /// The `sintra-speech` executable [default: next to `sintra`, else on PATH].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binary: Option<PathBuf>,
}

fn default_socket() -> PathBuf {
    PathBuf::from("sintra-speech.sock")
}

fn default_locales() -> Vec<Locale> {
    vec![Locale::Ru, Locale::En]
}

fn default_locale() -> Locale {
    Locale::Ru
}

fn default_end_of_turn() -> u32 {
    500
}

fn default_name_boost() -> u8 {
    5
}

fn default_spawn() -> bool {
    true
}

impl Default for SpeechConfig {
    fn default() -> Self {
        Self {
            socket: default_socket(),
            tcp: None,
            models_dir: None,
            locales: default_locales(),
            default_locale: default_locale(),
            stt: LocaleModels::default(),
            tts: LocaleModels::default(),
            stt_threads: None,
            tts_threads: None,
            end_of_turn_ms: default_end_of_turn(),
            name_boost: default_name_boost(),
            spawn: default_spawn(),
            binary: None,
        }
    }
}

impl SpeechConfig {
    /// Most ONNX threads a setting may ask for; a Pi has four cores.
    pub const MAX_THREADS: usize = 16;

    /// Checks the ranges and that the default language is loaded.
    pub fn validate(&self) -> Result<(), String> {
        if self.locales.is_empty() {
            return Err("speech.locales needs at least one language".into());
        }
        let mut seen = Vec::new();
        for locale in &self.locales {
            if seen.contains(locale) {
                return Err("speech.locales repeats a language".into());
            }
            seen.push(*locale);
        }
        if !self.locales.contains(&self.default_locale) {
            return Err("speech.default_locale must be one of speech.locales".into());
        }
        for (key, value) in [
            ("stt_threads", self.stt_threads),
            ("tts_threads", self.tts_threads),
        ] {
            if value.is_some_and(|n| n == 0 || n > Self::MAX_THREADS) {
                return Err(format!("speech.{key} must be 1-{}", Self::MAX_THREADS));
            }
        }
        if !(100..=3000).contains(&self.end_of_turn_ms) {
            return Err("speech.end_of_turn_ms must be 100-3000".into());
        }
        if self.name_boost > 20 {
            return Err("speech.name_boost must be 0-20".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::SpeechConfig;
    use sintra_shared::Locale;

    #[test]
    fn defaults_are_valid_and_inconsistent_values_are_not() {
        assert!(SpeechConfig::default().validate().is_ok());
        let only_en = SpeechConfig {
            locales: vec![Locale::En],
            ..SpeechConfig::default()
        };
        assert!(only_en.validate().is_err(), "default ru is not loaded");
        let twice = SpeechConfig {
            locales: vec![Locale::Ru, Locale::Ru],
            ..SpeechConfig::default()
        };
        assert!(twice.validate().is_err());
        let zero = SpeechConfig {
            stt_threads: Some(0),
            ..SpeechConfig::default()
        };
        assert!(zero.validate().is_err());
    }
}
