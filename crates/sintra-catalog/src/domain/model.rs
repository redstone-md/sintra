//! What a model can do, as the dashboard shows it.

use serde::Serialize;
use std::collections::HashMap;

/// One model and its capabilities.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ModelInfo {
    /// Id to put in `model`.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Model family, such as `gpt-oss`.
    pub family: Option<String>,
    /// Supports tool calling; Sintra needs it for anything beyond chat.
    pub tool_call: bool,
    /// Has a reasoning mode.
    pub reasoning: bool,
    /// Accepts file attachments.
    pub attachment: bool,
    /// Input modalities: `text`, `image`, `audio`, `video`, `pdf`.
    pub input: Vec<String>,
    /// Output modalities.
    pub output: Vec<String>,
    /// Context window in tokens.
    pub context: Option<u64>,
    /// Longest reply in tokens.
    pub output_limit: Option<u64>,
    /// US dollars per million input tokens.
    pub cost_input: Option<f64>,
    /// US dollars per million output tokens.
    pub cost_output: Option<f64>,
    /// Both costs are zero.
    pub free: bool,
    /// Weights are published.
    pub open_weights: bool,
    /// `alpha`, `beta` or `deprecated`.
    pub status: Option<String>,
    /// Knowledge cut-off, such as `2024-06`.
    pub knowledge: Option<String>,
    /// Release date, `YYYY-MM-DD`.
    pub release_date: Option<String>,
}

/// Models per catalogue provider id.
pub type ProviderModels = HashMap<String, Vec<ModelInfo>>;

/// The answer for one preset.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ModelList {
    /// `models.dev`, `curated` for a list shipped with Sintra, or `none` when
    /// the preset has no catalogue entry.
    pub source: &'static str,
    /// When the catalogue was fetched, in Unix seconds; `null` with no source.
    pub fetched_at: Option<u64>,
    /// Newest first.
    pub models: Vec<ModelInfo>,
}

/// The model with id `id` in `models`: the same id, ignoring ASCII case, or
/// else the same name after the vendor prefix (`openai/gpt-oss-120b` and
/// `gpt-oss-120b`), because providers spell ids differently.
pub fn find_model<'a>(models: &'a [ModelInfo], id: &str) -> Option<&'a ModelInfo> {
    let bare = |id: &str| id.rsplit('/').next().unwrap_or(id).to_ascii_lowercase();
    models
        .iter()
        .find(|model| model.id.eq_ignore_ascii_case(id))
        .or_else(|| models.iter().find(|model| bare(&model.id) == bare(id)))
}
