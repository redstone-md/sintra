//! The `/config` response: the configuration without secret values.

use serde::Serialize;
use sintra_config::{ChannelsConfig, ListenMode, Profile, ProviderKind, SecretSource};
use sintra_media::SourceKind;

/// The configuration as the dashboard sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConfigDto {
    /// The `sintra.toml` the gateway reads and writes.
    pub path: String,
    /// Hardware profile.
    pub profile: Profile,
    /// LLM providers.
    pub llm: LlmDto,
    /// Voice behaviour.
    pub voice: VoiceDto,
    /// Music sources.
    pub music: MusicDto,
    /// Chat channels switched on; their tokens are secrets and not included.
    pub channels: ChannelsConfig,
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
}

/// The `[music]` section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MusicDto {
    /// Enabled sources.
    pub sources: Vec<SourceKind>,
}
