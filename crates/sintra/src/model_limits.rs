//! Context windows of the configured models: the provider's own
//! `context_window`, else models.dev through the shared catalogue.

use sintra_agent::{ModelLimits, ModelLimitsSource};
use sintra_catalog::ModelCatalog;
use sintra_config::ConfigStore;
use std::sync::Arc;

/// Finds a provider's model limits without waiting for the network.
pub struct ConfiguredLimits {
    store: Arc<ConfigStore>,
    catalog: Arc<ModelCatalog>,
}

impl ConfiguredLimits {
    /// Reads `store` for the providers and `catalog` for models.dev.
    pub fn new(store: Arc<ConfigStore>, catalog: Arc<ModelCatalog>) -> Self {
        Self { store, catalog }
    }
}

impl ModelLimitsSource for ConfiguredLimits {
    fn limits(&self, provider: &str, model: &str) -> Option<ModelLimits> {
        let config = self.store.get();
        let provider = config.llm.providers.iter().find(|p| p.name == provider)?;
        if let Some(context) = provider.context_window {
            return Some(ModelLimits {
                context,
                output: None,
            });
        }
        let preset = provider.preset.as_deref()?;
        let found = self.catalog.cached(preset, model);
        if found.is_none() {
            // Fetched in the background; this turn uses the default window.
            // The catalogue pauses after a failure, so this cannot hammer it.
            let catalog = self.catalog.clone();
            if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                runtime.spawn(async move { catalog.refresh().await });
            }
        }
        let info = found?;
        let tokens = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
        Some(ModelLimits {
            context: tokens(info.context?),
            output: info.output_limit.map(tokens),
        })
    }
}
