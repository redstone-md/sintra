//! The `/config` response: the configuration without secret values.

use serde::Serialize;
use sintra_config::{
    AgentConfig, BargeInScope, BrowserEngine, FollowUpScope, ListenMode, MemoryConfig, Profile,
    ProviderKind, SchedulerConfig, SecretSource, ToolsConfig,
};
use sintra_media::SourceKind;
use std::collections::BTreeMap;

/// The configuration as the dashboard sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConfigDto {
    /// The `sintra.toml` the gateway reads and writes.
    pub path: String,
    /// Hardware profile.
    pub profile: Profile,
    /// LLM providers.
    pub llm: LlmDto,
    /// Agent loop limits, sent back unchanged so a save keeps them.
    pub agent: AgentConfig,
    /// Voice behaviour.
    pub voice: VoiceDto,
    /// Music sources.
    pub music: MusicDto,
    /// Chat channels; their tokens are secrets and only their source is included.
    pub channels: ChannelsDto,
    /// Built-in tool groups and their settings.
    pub tools: ToolsDto,
    /// Timers, alarms and reminders.
    pub scheduler: SchedulerConfig,
    /// Long-term memory limits.
    pub memory: MemoryConfig,
    /// The part of `[browser]` the dashboard edits.
    pub browser: BrowserEngineDto,
    /// `[lichess]`: whether it is on (file-only) and where `LICHESS_TOKEN`
    /// was found, so the dashboard can store the token.
    pub lichess: ChannelDto,
}

/// `[browser] engine`; the rest of the section is file-only. A change
/// applies at the next start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BrowserEngineDto {
    /// The browser Sintra drives.
    pub engine: BrowserEngine,
}

/// The `[tools]` section with where each search key was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolsDto {
    /// The section as configured.
    #[serde(flatten)]
    pub config: ToolsConfig,
    /// Every configured search key name and where its value was found, or
    /// `None` when it is missing. Values are never included.
    pub key_sources: BTreeMap<String, Option<SecretSource>>,
}

/// The `[channels]` section with where each bot token was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChannelsDto {
    /// `[channels.telegram]`.
    pub telegram: ChannelDto,
    /// `[channels.discord]`.
    pub discord: ChannelDto,
}

/// One channel; the token itself is never included.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChannelDto {
    /// Connect when the token is set.
    pub enabled: bool,
    /// Fixed name of the bot token, so the dashboard can store it.
    pub token_name: &'static str,
    /// Where the token was found, or `None` when it is missing.
    pub token_source: Option<SecretSource>,
}

/// The `[llm]` section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LlmDto {
    /// Providers in preference order.
    pub providers: Vec<ProviderDto>,
}

/// One provider; the key itself is never included.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProviderDto {
    /// Short name.
    pub name: String,
    /// Catalogue preset it was created from.
    pub preset: Option<String>,
    /// Wire protocol.
    pub kind: ProviderKind,
    /// API base URL.
    pub base_url: String,
    /// Model id.
    pub model: String,
    /// Name of the key.
    pub api_key_env: Option<String>,
    /// The model's context window, when set to override models.dev.
    pub context_window: Option<usize>,
    /// Where the key was found, or `None` when it is missing or not needed.
    pub key_source: Option<SecretSource>,
}

/// The `[voice]` section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VoiceDto {
    /// Active listening modes.
    pub listen: Vec<ListenMode>,
    /// Name spellings for addressing.
    pub names: Vec<String>,
    /// Highest volume a command can set, in percent.
    pub volume_ceiling: u8,
    /// Rejoin voice channels and restore music after a restart.
    pub restore: bool,
    /// Saved voice state older than this many minutes is not restored.
    pub restore_max_age_minutes: u32,
    /// Seconds after a reply when the name is not needed; 0 is off.
    pub follow_up_seconds: u32,
    /// Who may follow up without the name.
    pub follow_up_scope: FollowUpScope,
    /// Quiet minutes that end chat mode.
    pub chat_idle_minutes: u32,
    /// Whose voice over a reply stops it.
    pub barge_in_scope: BargeInScope,
    /// Milliseconds of talking over a reply that stop it.
    pub barge_in_ms: u32,
    /// The agent marks up mood, volume and pauses in spoken replies.
    pub expressive: bool,
    /// It may also play sound effects.
    pub expressive_sounds: bool,
}

/// The `[music]` section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MusicDto {
    /// Enabled sources.
    pub sources: Vec<SourceKind>,
}
