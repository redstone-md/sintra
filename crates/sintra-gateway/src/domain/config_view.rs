//! The `/config` response: the configuration without secret values.

use serde::Serialize;
use sintra_config::{ListenMode, Profile, ProviderKind};
use sintra_media::SourceKind;

/// The configuration as the dashboard sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConfigDto {
    /// Hardware profile.
    pub profile: Profile,
    /// LLM providers.
    pub llm: LlmDto,
    /// Voice behaviour.
    pub voice: VoiceDto,
    /// Music sources.
    pub music: MusicDto,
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
    /// Wire protocol.
    pub kind: ProviderKind,
    /// API base URL.
    pub base_url: String,
    /// Model id.
    pub model: String,
    /// Name of the environment variable that holds the key.
    pub api_key_env: Option<String>,
    /// Whether that variable is set and non-empty.
    pub key_present: bool,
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
