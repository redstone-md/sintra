//! Presents the loaded configuration without secret values.

use crate::domain::config_view::{ConfigDto, LlmDto, MusicDto, ProviderDto, VoiceDto};
use sintra_config::{Config, ProviderConfig};
use std::sync::Arc;

/// Tells whether a secret is available without revealing it.
pub trait SecretPresence: Send + Sync {
    /// Whether the named secret is set and non-empty.
    fn is_present(&self, name: &str) -> bool;
}

/// Secrets held in process environment variables.
#[derive(Debug, Clone, Copy, Default)]
pub struct EnvSecrets;

impl SecretPresence for EnvSecrets {
    fn is_present(&self, name: &str) -> bool {
        std::env::var_os(name).is_some_and(|value| !value.is_empty())
    }
}

/// Maps the configuration into the dashboard view.
pub struct ConfigService {
    config: Config,
    secrets: Arc<dyn SecretPresence>,
}

impl ConfigService {
    /// Creates the service over a validated configuration.
    pub fn new(config: Config, secrets: Arc<dyn SecretPresence>) -> Self {
        Self { config, secrets }
    }

    /// The configuration view.
    pub fn view(&self) -> ConfigDto {
        let config = &self.config;
        ConfigDto {
            profile: config.profile,
            llm: LlmDto {
                providers: config
                    .llm
                    .providers
                    .iter()
                    .map(|p| self.provider(p))
                    .collect(),
            },
            voice: VoiceDto {
                listen: config.voice.listen.clone(),
                names: config.voice.names.clone(),
                volume_ceiling: config.voice.volume_ceiling,
            },
            music: MusicDto {
                sources: config.music.sources.clone(),
            },
        }
    }

    fn provider(&self, provider: &ProviderConfig) -> ProviderDto {
        ProviderDto {
            name: provider.name.clone(),
            kind: provider.kind,
            base_url: provider.base_url.clone(),
            model: provider.model.clone(),
            api_key_env: provider.api_key_env.clone(),
            key_present: provider
                .api_key_env
                .as_deref()
                .is_some_and(|var| self.secrets.is_present(var)),
        }
    }
}
