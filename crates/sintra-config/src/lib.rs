//! Configuration domain: parsing, validating and saving `sintra.toml`, and
//! the provider keys kept beside it.

pub mod domain;
pub mod infrastructure;

pub use domain::agent::AgentConfig;
pub use domain::browser::{BrowserConfig, BrowserEngine};
pub use domain::channels::{ChannelKind, ChannelToggle, ChannelsConfig, DiscordToggle};
pub use domain::chatgpt::{ChatgptAccount, ChatgptTokens};
pub use domain::config::{Config, ConfigError};
pub use domain::context_budget::ContextBudget;
pub use domain::host::Host;
pub use domain::lichess::{LichessConfig, LichessReply};
pub use domain::llm::{LlmConfig, ProviderConfig, ProviderKind};
pub use domain::mcp::{McpConfig, McpServerConfig, McpToolConfig, ToolRisk, expand, secret_refs};
pub use domain::memory::{GroupSharing, MemoryConfig};
pub use domain::metrics::MetricsConfig;
pub use domain::persona::PersonaConfig;
pub use domain::profile::Profile;
pub use domain::recording::RecordingConfig;
pub use domain::scheduler::SchedulerConfig;
pub use domain::secret::{SecretName, SecretSource};
pub use domain::speech::{LocaleModels, SpeechConfig};
pub use domain::speech_cloud::{CloudLanguage, FinalRecognizerKind, NvidiaSttConfig};
pub use domain::tools::{ToolGroup, ToolsConfig, WeatherToolsConfig};
pub use domain::voice::{BargeInScope, FollowUpScope, ListenMode, MusicConfig, VoiceConfig};
pub use domain::watch::WatchConfig;
pub use domain::web_tools::{SearchProvider, WebToolsConfig};
pub use infrastructure::chatgpt_store::ChatgptAuthStore;
pub use infrastructure::config_store::ConfigStore;
pub use infrastructure::secret_store::{SecretError, SecretStore};
