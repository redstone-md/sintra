//! Provider presets and the model catalogue used by the dashboard to configure
//! the LLM chain.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::catalog::{ModelCatalog, ModelSource};
pub use domain::error::CatalogError;
pub use domain::model::{ModelInfo, ModelList, ProviderModels, find_model};
pub use domain::preset::{PRESETS, ProviderPreset};
pub use infrastructure::models_dev::ModelsDev;
