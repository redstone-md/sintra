//! Configuration domain: parsing, validating and saving `sintra.toml`, and
//! the provider keys kept beside it.

pub mod domain;
pub mod infrastructure;

pub use domain::agent::AgentConfig;
pub use domain::channels::{ChannelKind, ChannelToggle, ChannelsConfig, DiscordToggle};
pub use domain::chatgpt::{ChatgptAccount, ChatgptTokens};
pub use domain::config::{Config, ConfigError};
pub use domain::llm::{LlmConfig, ProviderConfig, ProviderKind};
pub use domain::mcp::{McpConfig, McpServerConfig, McpToolConfig, ToolRisk, expand, secret_refs};
pub use domain::profile::Profile;
pub use domain::secret::{SecretName, SecretSource};
pub use domain::speech::{LocaleModels, SpeechConfig};
pub use domain::voice::{ListenMode, MusicConfig, VoiceConfig};
pub use infrastructure::chatgpt_store::ChatgptAuthStore;
pub use infrastructure::config_store::ConfigStore;
pub use infrastructure::secret_store::{SecretError, SecretStore};
