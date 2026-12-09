//! Provider presets and their models.

use crate::domain::catalog::PresetsDto;
use crate::domain::error::GatewayError;
use sintra_catalog::{ModelCatalog, ModelList, PRESETS};

/// `/catalog` use cases.
pub struct CatalogService {
    catalog: ModelCatalog,
}

impl CatalogService {
    /// Creates the service over a model catalogue.
    pub fn new(catalog: ModelCatalog) -> Self {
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
