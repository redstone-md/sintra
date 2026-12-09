//! The `/catalog` responses.

use serde::Serialize;
use sintra_catalog::ProviderPreset;

/// `GET /catalog/presets`.
#[derive(Debug, Clone, Serialize)]
pub struct PresetsDto {
    /// Every preset.
    pub presets: &'static [ProviderPreset],
}

/// `PUT /secrets/{name}` body.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecretRequest {
    /// The key value.
    pub value: String,
}
