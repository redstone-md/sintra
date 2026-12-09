//! Builds providers and the chain from `sintra.toml`.

use crate::application::chain::ProviderChain;
use crate::domain::provider::{KeyLookup, Provider, ProviderError};
use crate::infrastructure::http::HttpProvider;
use sintra_config::{Config, ConfigStore, ProviderConfig, SecretName, SecretStore};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

impl KeyLookup for SecretStore {
    fn key(&self, name: &str) -> Option<String> {
        // Checked again here so no path can hand Sintra's own secrets to a provider.
        SecretName::is_provider_key(name)
            .then(|| self.get(name))
            .flatten()
    }
}

/// Shares one HTTP client and one key store between providers.
#[derive(Clone)]
pub struct ProviderFactory {
    client: reqwest::Client,
    keys: Arc<dyn KeyLookup>,
}

impl ProviderFactory {
    /// Creates the factory. A rustls crypto provider must be installed first.
    pub fn new(keys: Arc<dyn KeyLookup>) -> Result<Self, ProviderError> {
        // Reasoning models can think for a minute before the first token.
        let client = reqwest::Client::builder()
            .user_agent(concat!("sintra/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|e| ProviderError::Unavailable(e.to_string()))?;
        Ok(Self { client, keys })
    }

    /// One provider.
    pub fn provider(&self, config: &ProviderConfig) -> Arc<dyn Provider> {
        Arc::new(HttpProvider::new(
            config.clone(),
            self.keys.clone(),
            self.client.clone(),
        ))
    }

    /// The chain in config order.
    pub fn chain(&self, config: &Config) -> ProviderChain {
        ProviderChain::new(
            config
                .llm
                .providers
                .iter()
                .map(|p| self.provider(p))
                .collect(),
        )
    }
}

/// The chain for the current configuration, rebuilt when a saved configuration
/// replaces it. Keys need no rebuild: providers read them per request.
pub struct LiveChain {
    store: Arc<ConfigStore>,
    factory: ProviderFactory,
    cached: Mutex<Option<(Arc<Config>, Arc<ProviderChain>)>>,
}

impl LiveChain {
    /// Creates the holder.
    pub fn new(store: Arc<ConfigStore>, factory: ProviderFactory) -> Self {
        Self {
            store,
            factory,
            cached: Mutex::new(None),
        }
    }

    /// The chain for the configuration in force now.
    pub fn current(&self) -> Arc<ProviderChain> {
        let config = self.store.get();
        let mut cached = self.cached.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((built_for, chain)) = cached.as_ref()
            && Arc::ptr_eq(built_for, &config)
        {
            return chain.clone();
        }
        let chain = Arc::new(self.factory.chain(&config));
        *cached = Some((config, chain.clone()));
        chain
    }

    /// The factory, for one-off providers such as a connection test.
    pub fn factory(&self) -> &ProviderFactory {
        &self.factory
    }
}
