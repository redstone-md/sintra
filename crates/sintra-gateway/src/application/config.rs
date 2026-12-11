//! Reads and saves the configuration without exposing key values.

use crate::domain::config_view::{
    BrowserEngineDto, ChannelDto, ChannelsDto, ConfigDto, LlmDto, MusicDto, ProviderDto, ToolsDto,
    VoiceDto,
};
use crate::domain::error::GatewayError;
use sintra_config::{
    ChannelKind, Config, ConfigError, ConfigStore, LichessConfig, ProviderConfig, SearchProvider,
    SecretStore,
};
use std::sync::Arc;

/// `/config` use cases.
pub struct ConfigService {
    store: Arc<ConfigStore>,
    secrets: Arc<SecretStore>,
}

impl ConfigService {
    /// Creates the service over the live configuration and the key store.
    pub fn new(store: Arc<ConfigStore>, secrets: Arc<SecretStore>) -> Self {
        Self { store, secrets }
    }

    /// The configuration view.
    pub fn view(&self) -> ConfigDto {
        let config = self.store.get();
        ConfigDto {
            path: self.store.path().display().to_string(),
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
                restore: config.voice.restore,
                restore_max_age_minutes: config.voice.restore_max_age_minutes,
                follow_up_seconds: config.voice.follow_up_seconds,
                follow_up_scope: config.voice.follow_up_scope,
                chat_idle_minutes: config.voice.chat_idle_minutes,
                barge_in_scope: config.voice.barge_in_scope,
                barge_in_ms: config.voice.barge_in_ms,
                expressive: config.voice.expressive,
                expressive_sounds: config.voice.expressive_sounds,
            },
            agent: config.agent.clone(),
            music: MusicDto {
                sources: config.music.sources.clone(),
            },
            channels: ChannelsDto {
                telegram: self.channel(&config, ChannelKind::Telegram),
                discord: self.channel(&config, ChannelKind::Discord),
            },
            tools: self.tools(&config),
            scheduler: config.scheduler.clone(),
            memory: config.memory,
            browser: BrowserEngineDto {
                engine: config.browser.engine,
            },
            lichess: ChannelDto {
                enabled: config.lichess.enabled,
                token_name: LichessConfig::TOKEN,
                token_source: self.secrets.source(LichessConfig::TOKEN),
            },
        }
    }

    /// Validates, saves and applies a new configuration.
    pub fn update(&self, mut config: Config) -> Result<ConfigDto, GatewayError> {
        config.keep_file_only(&self.store.get());
        self.store.replace(config).map_err(save_error)?;
        Ok(self.view())
    }

    fn channel(&self, config: &Config, kind: ChannelKind) -> ChannelDto {
        ChannelDto {
            enabled: config.channels.enabled(kind),
            token_name: kind.token_name(),
            token_source: self.secrets.source(kind.token_name()),
        }
    }

    fn tools(&self, config: &Config) -> ToolsDto {
        let key_sources = SearchProvider::ALL
            .into_iter()
            .flat_map(|provider| config.tools.web.keys(provider))
            .map(|name| (name.clone(), self.secrets.source(name)))
            .collect();
        ToolsDto {
            config: config.tools.clone(),
            key_sources,
        }
    }

    fn provider(&self, provider: &ProviderConfig) -> ProviderDto {
        ProviderDto {
            name: provider.name.clone(),
            preset: provider.preset.clone(),
            kind: provider.kind,
            base_url: provider.base_url.clone(),
            model: provider.model.clone(),
            api_key_env: provider.api_key_env.clone(),
            context_window: provider.context_window,
            key_source: provider
                .api_key_env
                .as_deref()
                .and_then(|name| self.secrets.source(name)),
        }
    }
}

/// A failed save as the API reports it.
pub(crate) fn save_error(error: ConfigError) -> GatewayError {
    match error {
        ConfigError::Invalid(_) | ConfigError::Parse(_) => {
            GatewayError::InvalidConfig(error.to_string())
        }
        ConfigError::Read { .. } | ConfigError::Write { .. } => {
            tracing::error!(%error, "cannot save the configuration");
            GatewayError::Storage(error.to_string())
        }
    }
}
