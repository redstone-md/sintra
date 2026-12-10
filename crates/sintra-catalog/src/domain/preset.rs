//! Ready-made providers: endpoint, key name and catalogue id filled in.

use serde::Serialize;
use sintra_config::ProviderKind;

pub use super::presets::PRESETS;

/// A provider the dashboard can add in one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ProviderPreset {
    /// Stable id, stored as `preset` in `sintra.toml`.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Wire protocol.
    pub kind: ProviderKind,
    /// API base URL.
    pub base_url: &'static str,
    /// Conventional key name; `None` for keyless local servers.
    pub api_key_env: Option<&'static str>,
    /// Provider id on models.dev; `None` when it has no entry.
    pub models_dev: Option<&'static str>,
    /// Has a free tier usable for Sintra (see `docs/providers.md`).
    pub free_tier: bool,
    /// Runs on your own machine or LAN.
    pub local: bool,
    /// Where to create a key.
    pub signup_url: Option<&'static str>,
    /// A tool-calling model to start with.
    pub default_model: Option<&'static str>,
}

impl ProviderPreset {
    /// Finds a preset by id.
    pub fn find(id: &str) -> Option<&'static ProviderPreset> {
        PRESETS.iter().find(|preset| preset.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::PRESETS;
    use sintra_config::ProviderKind;
    use std::collections::HashSet;

    #[test]
    fn preset_ids_are_unique_and_urls_are_absolute() {
        let mut ids = HashSet::new();
        for preset in PRESETS {
            assert!(ids.insert(preset.id), "duplicate {}", preset.id);
            assert!(preset.base_url.starts_with("http"), "{}", preset.id);
            let keyless = preset.local || preset.kind == ProviderKind::Chatgpt;
            assert_eq!(keyless, preset.api_key_env.is_none(), "{}", preset.id);
        }
    }
}
