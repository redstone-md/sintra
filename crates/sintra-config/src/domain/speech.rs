//! The `[speech]` section: the local speech process `sintra-speech`.

use crate::domain::data_dir::data_path;
use crate::domain::speech_cloud::{FinalRecognizerKind, NvidiaSttConfig};
use serde::{Deserialize, Serialize};
use sintra_shared::Locale;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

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

    /// Sets or clears the name for a language.
    pub fn set(&mut self, locale: Locale, name: Option<String>) {
        match locale {
            Locale::Ru => self.ru = name,
            Locale::En => self.en = name,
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
    /// Second-pass recognizer per language: an offline model that decodes
    /// each finished utterance again for the final transcript.
    #[serde(default)]
    pub second_pass_stt: LocaleModels,
    /// Decode finished utterances again with `second_pass_stt` [default: on
    /// for the `desktop` and `server` profiles]. The streaming recognizer
    /// still gives the partial transcripts; its final text is used when the
    /// second pass fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_pass: Option<bool>,
    /// Default voice per language; a person's or a room's choice overrides it.
    #[serde(default)]
    pub tts: LocaleModels,
    /// Speaking rate in percent of normal (50-200), unless a person chose
    /// their own.
    #[serde(default = "default_tts_rate")]
    pub tts_rate: u16,
    /// Bring every voice to the same loudness with its measured gain.
    #[serde(default = "default_true")]
    pub tts_normalize: bool,
    /// Restore ё and place word stress in Russian text before synthesis
    /// with the RUAccent models (`ruaccent-tiny`, 28 MB, downloaded with
    /// the other models). Vosk voices read the stress; every Russian voice
    /// gets ё.
    #[serde(default = "default_true")]
    pub tts_stress: bool,
    /// Memory for loaded voices in MB [default: from the profile]. Voices
    /// load on first use and the least recently used ones are unloaded to
    /// stay within it; the default voices are loaded at start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tts_memory_mb: Option<u32>,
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
    #[serde(default = "default_true")]
    pub spawn: bool,
    /// The `sintra-speech` executable [default: next to `sintra`, else on PATH].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binary: Option<PathBuf>,
    /// Who gives the final transcript of each utterance. `nvidia` sends the
    /// audio of every finished utterance to NVIDIA.
    #[serde(default)]
    pub final_recognizer: FinalRecognizerKind,
    /// Directory where `sintra-speech serve` saves the first two minutes of
    /// every voice stream it receives, for `sintra-speech diagnose`; unset
    /// (the default) records nothing. Relative paths are beside the config.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture_dir: Option<PathBuf>,
    /// `[speech.nvidia]`, used when `final_recognizer = "nvidia"`.
    #[serde(default, skip_serializing_if = "NvidiaSttConfig::is_default")]
    pub nvidia: NvidiaSttConfig,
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

/// 700 ms: at 500 ms a natural pause split one in three read sentences
/// into two turns, and the agent got half a request (docs/speech.md).
fn default_end_of_turn() -> u32 {
    700
}

fn default_name_boost() -> u8 {
    SpeechConfig::DEFAULT_NAME_BOOST
}

fn default_true() -> bool {
    true
}

fn default_tts_rate() -> u16 {
    100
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
            second_pass_stt: LocaleModels::default(),
            second_pass: None,
            tts: LocaleModels::default(),
            tts_rate: default_tts_rate(),
            tts_normalize: true,
            tts_stress: true,
            tts_memory_mb: None,
            stt_threads: None,
            tts_threads: None,
            end_of_turn_ms: default_end_of_turn(),
            name_boost: default_name_boost(),
            spawn: true,
            binary: None,
            final_recognizer: FinalRecognizerKind::Local,
            capture_dir: None,
            nvidia: NvidiaSttConfig::default(),
        }
    }
}

impl SpeechConfig {
    /// Most ONNX threads a setting may ask for; a Pi has four cores.
    pub const MAX_THREADS: usize = 16;

    /// [`Self::name_boost`] when unset; catalog boosts are tuned at it.
    pub const DEFAULT_NAME_BOOST: u8 = 5;

    /// Allowed [`Self::tts_rate`], in percent.
    pub const TTS_RATES: std::ops::RangeInclusive<u16> = 50..=200;

    /// The models directory: `models_dir` beside the configuration at
    /// `config_path`, else `$XDG_DATA_HOME/sintra/models`, else
    /// `~/.local/share/sintra/models`, else `models` in the working directory.
    pub fn models_dir(&self, config_path: &Path) -> PathBuf {
        data_path(config_path, self.models_dir.as_deref(), "models")
    }

    /// The default speaking rate as a factor of normal.
    pub fn tts_speed(&self) -> f32 {
        f32::from(self.tts_rate) / 100.0
    }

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
        if !Self::TTS_RATES.contains(&self.tts_rate) {
            return Err("speech.tts_rate must be 50-200".into());
        }
        if self.tts_memory_mb == Some(0) {
            return Err("speech.tts_memory_mb must be above 0".into());
        }
        if self.name_boost > 20 {
            return Err("speech.name_boost must be 0-20".into());
        }
        self.nvidia.validate()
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
