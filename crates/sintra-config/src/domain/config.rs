//! The root of `sintra.toml`.

use crate::domain::agent::AgentConfig;
use crate::domain::browser::BrowserConfig;
use crate::domain::channels::ChannelsConfig;
use crate::domain::lichess::LichessConfig;
use crate::domain::llm::LlmConfig;
use crate::domain::mcp::McpConfig;
use crate::domain::memory::MemoryConfig;
use crate::domain::metrics::MetricsConfig;
use crate::domain::profile::Profile;
use crate::domain::recording::RecordingConfig;
use crate::domain::scheduler::SchedulerConfig;
use crate::domain::speech::SpeechConfig;
use crate::domain::tools::ToolsConfig;
use crate::domain::voice::{MusicConfig, VoiceConfig};
use crate::domain::watch::WatchConfig;
use serde::{Deserialize, Serialize};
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
    /// The file could not be written.
    #[error("cannot write {path}: {source}")]
    Write {
        /// The file.
        path: String,
        /// The I/O error.
        source: std::io::Error,
    },
}

/// The whole configuration.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Hardware profile.
    #[serde(default)]
    pub profile: Profile,
    /// LLM providers.
    pub llm: LlmConfig,
    /// Agent loop limits and conversation memory.
    #[serde(default)]
    pub agent: AgentConfig,
    /// Voice behaviour.
    #[serde(default)]
    pub voice: VoiceConfig,
    /// Music sources.
    #[serde(default)]
    pub music: MusicConfig,
    /// Chat platforms.
    #[serde(default)]
    pub channels: ChannelsConfig,
    /// The local speech process.
    #[serde(default)]
    pub speech: SpeechConfig,
    /// Built-in tool groups and their settings.
    #[serde(default)]
    pub tools: ToolsConfig,
    /// Long-term memory of facts and profiles per person.
    #[serde(default)]
    pub memory: MemoryConfig,
    /// Timers, alarms and reminders.
    #[serde(default)]
    pub scheduler: SchedulerConfig,
    /// Watches the agent sets on web pages.
    #[serde(default)]
    pub watch: WatchConfig,
    /// The built-in browser.
    #[serde(default)]
    pub browser: BrowserConfig,
    /// Lichess through the Bot API.
    #[serde(default)]
    pub lichess: LichessConfig,
    /// MCP servers.
    #[serde(default)]
    pub mcp: McpConfig,
    /// Voice-room recordings.
    #[serde(default)]
    pub recording: RecordingConfig,
    /// Load and latency metrics.
    #[serde(default)]
    pub metrics: MetricsConfig,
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

    /// Validates and renders TOML text.
    pub fn to_toml(&self) -> Result<String, ConfigError> {
        self.validate()?;
        toml::to_string_pretty(self).map_err(|e| ConfigError::Invalid(e.to_string()))
    }

    /// Reads, parses and validates a file.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: path.display().to_string(),
            source,
        })?;
        Self::from_toml(&text)
    }

    /// Copies the settings the dashboard does not edit from `current`, so a
    /// save from the dashboard keeps them: the speech loopback, the soundpad
    /// directory and length cap, `[speech]`, yt-dlp, the default music request,
    /// the Discord voice switches, `[watch]`, `[browser]` apart from its
    /// `engine`, `[recording]`, `[metrics]` and `[mcp]`, which has its own
    /// endpoints.
    pub fn keep_file_only(&mut self, current: &Config) {
        self.mcp = current.mcp.clone();
        self.recording = current.recording.clone();
        self.metrics = current.metrics.clone();
        self.watch = current.watch.clone();
        self.lichess = current.lichess.clone();
        let engine = self.browser.engine;
        self.browser = current.browser.clone();
        self.browser.engine = engine;
        self.voice.speech_loopback = current.voice.speech_loopback;
        self.voice.soundpad_dir = current.voice.soundpad_dir.clone();
        self.voice.soundpad_max_seconds = current.voice.soundpad_max_seconds;
        self.speech = current.speech.clone();
        self.music.ytdlp = current.music.ytdlp.clone();
        self.music.default_request = current.music.default_request.clone();
        let discord = &mut self.channels.discord;
        discord.voice = current.channels.discord.voice;
        discord.voice_auto_join = current.channels.discord.voice_auto_join;
        discord.voice_idle_minutes = current.channels.discord.voice_idle_minutes;
    }

    /// Checks that the values are consistent.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.llm.providers.is_empty() {
            return Err(ConfigError::Invalid(
                "[llm] needs at least one provider".into(),
            ));
        }
        for provider in &self.llm.providers {
            provider.validate().map_err(ConfigError::Invalid)?;
        }
        unique(
            self.llm.providers.iter().map(|p| &p.name),
            "llm provider names",
        )?;
        self.agent.validate().map_err(ConfigError::Invalid)?;
        self.speech.validate().map_err(ConfigError::Invalid)?;
        self.tools.validate().map_err(ConfigError::Invalid)?;
        self.memory.validate().map_err(ConfigError::Invalid)?;
        self.scheduler.validate().map_err(ConfigError::Invalid)?;
        self.watch.validate().map_err(ConfigError::Invalid)?;
        self.browser.validate().map_err(ConfigError::Invalid)?;
        self.lichess.validate().map_err(ConfigError::Invalid)?;
        self.mcp.validate().map_err(ConfigError::Invalid)?;
        self.recording.validate().map_err(ConfigError::Invalid)?;
        self.metrics.validate().map_err(ConfigError::Invalid)?;
        unique(self.voice.listen.iter(), "voice.listen")?;
        self.voice
            .validate_conversation()
            .map_err(ConfigError::Invalid)?;
        unique(self.music.sources.iter(), "music.sources")?;
        if self.music.sources.is_empty() {
            return Err(ConfigError::Invalid(
                "music.sources needs at least one source".into(),
            ));
        }
        if self.voice.names.iter().any(|n| n.trim().is_empty()) {
            return Err(ConfigError::Invalid("voice.names has an empty name".into()));
        }
        if self.voice.volume_ceiling > Self::MAX_VOLUME {
            return Err(ConfigError::Invalid(format!(
                "voice.volume_ceiling must be at most {}",
                Self::MAX_VOLUME
            )));
        }
        if !(1..=VoiceConfig::MAX_RESTORE_AGE_MINUTES).contains(&self.voice.restore_max_age_minutes)
        {
            return Err(ConfigError::Invalid(format!(
                "voice.restore_max_age_minutes must be 1 to {}",
                VoiceConfig::MAX_RESTORE_AGE_MINUTES
            )));
        }
        if self.music.ytdlp.trim().is_empty() {
            return Err(ConfigError::Invalid(
                "music.ytdlp must name a program".into(),
            ));
        }
        if self.channels.discord.voice_idle_minutes == 0 {
            return Err(ConfigError::Invalid(
                "channels.discord.voice_idle_minutes must be at least 1".into(),
            ));
        }
        if self.voice.listen.is_empty() {
            return Err(ConfigError::Invalid(
                "voice.listen needs at least one mode".into(),
            ));
        }
        Ok(())
    }
}

/// Rejects a list with repeated entries.
fn unique<T: PartialEq + std::fmt::Debug>(
    items: impl Iterator<Item = T>,
    what: &str,
) -> Result<(), ConfigError> {
    let mut seen: Vec<T> = Vec::new();
    for item in items {
        if seen.contains(&item) {
            return Err(ConfigError::Invalid(format!("{what} repeats {item:?}")));
        }
        seen.push(item);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Config;
    use crate::domain::profile::Profile;

    #[test]
    fn the_shipped_example_is_valid() {
        let text = include_str!("../../../../configs/sintra.example.toml");
        let config = Config::from_toml(text).expect("example config must stay valid");
        assert_eq!(config.profile, Profile::Auto);
        assert!(config.llm.providers.len() >= 2);
        assert_eq!(
            config.channels,
            Default::default(),
            "channels ship disabled"
        );
    }

    #[test]
    fn agent_limits_outside_their_ranges_are_rejected() {
        let example = include_str!("../../../../configs/sintra.example.toml");
        assert_eq!(Config::from_toml(example).unwrap().agent.max_tool_rounds, 6);
        let too_many = example.replace("max_tool_rounds = 6", "max_tool_rounds = 31");
        assert!(Config::from_toml(&too_many).is_err());
        let keep_all = example.replace("summary_keep_messages = 10", "summary_keep_messages = 40");
        assert!(Config::from_toml(&keep_all).is_err());
    }

    #[test]
    fn a_config_without_providers_is_rejected() {
        assert!(Config::from_toml("[llm]\nproviders = []\n").is_err());
    }

    #[test]
    fn a_misspelled_key_is_rejected() {
        let text = include_str!("../../../../configs/sintra.example.toml")
            .replace("volume_ceiling", "volume_celing");
        assert!(Config::from_toml(&text).is_err());
    }

    #[test]
    fn a_repeated_provider_name_is_rejected() {
        let text = include_str!("../../../../configs/sintra.example.toml")
            .replace("name = \"gemini\"", "name = \"nim\"");
        assert!(Config::from_toml(&text).is_err());
    }
}
