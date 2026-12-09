//! Configuration domain: parsing and validating `sintra.toml`.

pub mod domain;

pub use domain::config::{Config, ConfigError};
pub use domain::llm::{LlmConfig, ProviderConfig, ProviderKind};
pub use domain::profile::Profile;
pub use domain::voice::{ListenMode, MusicConfig, VoiceConfig};
