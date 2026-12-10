//! Provider presets and their models.

use crate::domain::catalog::PresetsDto;
use crate::domain::error::GatewayError;
use sintra_catalog::{ModelCatalog, ModelList, PRESETS};
use std::sync::Arc;

/// `/catalog` use cases.
pub struct CatalogService {
    catalog: Arc<ModelCatalog>,
}

impl CatalogService {
    /// Creates the service over a model catalogue, shared with the agent,
    /// which reads context windows from it.
    pub fn new(catalog: Arc<ModelCatalog>) -> Self {
        Self { catalog }
    }

    /// Every preset.
    pub fn presets(&self) -> PresetsDto {
        PresetsDto { presets: PRESETS }
    }

    /// Models of one preset.
    pub async fn models(&self, preset: &str) -> Result<ModelList, GatewayError> {
        Ok(self.catalog.models(preset).await?)
    }
}
