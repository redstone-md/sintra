//! The root of `sintra.toml`.

use crate::domain::llm::LlmConfig;
use crate::domain::profile::Profile;
use crate::domain::voice::{MusicConfig, VoiceConfig};
use serde::Deserialize;
use std::path::Path;

/// Why a configuration was rejected.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The file could not be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// The file.
        path: String,
        /// The I/O error.
        source: std::io::Error,
    },
    /// The file is not valid TOML or does not match the schema.
    #[error("invalid config: {0}")]
    Parse(String),
    /// The values are inconsistent.
    #[error("invalid config: {0}")]
    Invalid(String),
}

/// The whole configuration.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Config {
    /// Hardware profile.
    #[serde(default)]
    pub profile: Profile,
    /// LLM providers.
    pub llm: LlmConfig,
    /// Voice behaviour.
    #[serde(default)]
    pub voice: VoiceConfig,
    /// Music sources.
    #[serde(default)]
    pub music: MusicConfig,
}

impl Config {
    /// Highest allowed volume ceiling, in percent.
    pub const MAX_VOLUME: u8 = 150;

    /// Parses and validates TOML text.
    pub fn from_toml(text: &str) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(text).map_err(|e| ConfigError::Parse(e.to_string()))?;
        config.validate()?;
        Ok(config)
    }

    /// Reads, parses and validates a file.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: path.display().to_string(),
            source,
        })?;
        Self::from_toml(&text)
    }

    fn validate(&self) -> Result<(), ConfigError> {
        if self.llm.providers.is_empty() {
            return Err(ConfigError::Invalid(
                "[llm] needs at least one provider".into(),
            ));
        }
        if self.voice.volume_ceiling > Self::MAX_VOLUME {
            return Err(ConfigError::Invalid(format!(
                "voice.volume_ceiling must be at most {}",
                Self::MAX_VOLUME
            )));
        }
        if self.voice.listen.is_empty() {
            return Err(ConfigError::Invalid(
                "voice.listen needs at least one mode".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Config;
    use crate::domain::profile::Profile;

    #[test]
    fn the_shipped_example_is_valid() {
        let text = include_str!("../../../../configs/sintra.example.toml");
        let config = Config::from_toml(text).expect("example config must stay valid");
        assert_eq!(config.profile, Profile::Pi4);
        assert!(config.llm.providers.len() >= 2);
    }

    #[test]
    fn a_config_without_providers_is_rejected() {
        assert!(Config::from_toml("[llm]\nproviders = []\n").is_err());
    }
}
