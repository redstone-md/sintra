//! The public catalogue at <https://models.dev/api.json>.

use crate::application::catalog::ModelSource;
use crate::domain::error::CatalogError;
use crate::domain::model::{ModelInfo, ProviderModels};
use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;

/// Fetches models.dev over HTTPS.
pub struct ModelsDev {
    client: reqwest::Client,
    url: String,
}

impl ModelsDev {
    /// The public endpoint.
    pub const URL: &str = "https://models.dev/api.json";

    /// Creates a source with its own HTTP client. A rustls crypto provider must
    /// be installed by the binary first.
    pub fn new() -> Result<Self, CatalogError> {
        let client = reqwest::Client::builder()
            .user_agent(concat!("sintra/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| CatalogError::Unavailable(e.to_string()))?;
        Ok(Self {
            client,
            url: Self::URL.to_owned(),
        })
    }
}

#[async_trait::async_trait]
impl ModelSource for ModelsDev {
    async fn fetch(&self, providers: &[&str]) -> Result<ProviderModels, CatalogError> {
        let unavailable = |e: reqwest::Error| CatalogError::Unavailable(e.to_string());
        let body = self
            .client
            .get(&self.url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(unavailable)?
            .bytes()
            .await
            .map_err(unavailable)?;
        parse(&body, providers)
    }
}

/// Keeps only the requested providers, so the Pi holds a few hundred models
/// rather than the whole catalogue.
pub(crate) fn parse(body: &[u8], providers: &[&str]) -> Result<ProviderModels, CatalogError> {
    let all: HashMap<String, RawProvider> =
        serde_json::from_slice(body).map_err(|e| CatalogError::Unavailable(e.to_string()))?;
    Ok(all
        .into_iter()
        .filter(|(id, _)| providers.contains(&id.as_str()))
        .map(|(id, provider)| {
            let models = provider.models.into_values().map(ModelInfo::from).collect();
            (id, models)
        })
        .collect())
}

#[derive(Deserialize)]
struct RawProvider {
    #[serde(default)]
    models: HashMap<String, RawModel>,
}

#[derive(Deserialize)]
struct RawModel {
    id: String,
    name: Option<String>,
    family: Option<String>,
    #[serde(default)]
    tool_call: bool,
    #[serde(default)]
    reasoning: bool,
    #[serde(default)]
    attachment: bool,
    #[serde(default)]
    open_weights: bool,
    #[serde(default)]
    modalities: RawModalities,
    #[serde(default)]
    limit: RawLimit,
    cost: Option<RawCost>,
    status: Option<String>,
    knowledge: Option<String>,
    release_date: Option<String>,
}

#[derive(Deserialize, Default)]
struct RawModalities {
    #[serde(default)]
    input: Vec<String>,
    #[serde(default)]
    output: Vec<String>,
}

#[derive(Deserialize, Default)]
struct RawLimit {
    context: Option<u64>,
    output: Option<u64>,
}

#[derive(Deserialize)]
struct RawCost {
    input: Option<f64>,
    output: Option<f64>,
}

impl From<RawModel> for ModelInfo {
    fn from(raw: RawModel) -> Self {
        let cost_input = raw.cost.as_ref().and_then(|c| c.input);
        let cost_output = raw.cost.as_ref().and_then(|c| c.output);
        Self {
            name: raw.name.unwrap_or_else(|| raw.id.clone()),
            id: raw.id,
            family: raw.family,
            tool_call: raw.tool_call,
            reasoning: raw.reasoning,
            attachment: raw.attachment,
            input: raw.modalities.input,
            output: raw.modalities.output,
            // models.dev writes 0 for an unknown limit.
            context: raw.limit.context.filter(|&n| n > 0),
            output_limit: raw.limit.output.filter(|&n| n > 0),
            free: cost_input == Some(0.0) && cost_output.unwrap_or(0.0) == 0.0,
            cost_input,
            cost_output,
            open_weights: raw.open_weights,
            status: raw.status,
            knowledge: raw.knowledge,
            release_date: raw.release_date,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn only_requested_providers_are_kept_with_their_capabilities() {
        let body = br#"{
          "groq": {"id": "groq", "models": {"gpt-oss-120b": {
            "id": "openai/gpt-oss-120b", "name": "GPT OSS 120B", "tool_call": true,
            "reasoning": true, "modalities": {"input": ["text"], "output": ["text"]},
            "limit": {"context": 131072, "output": 0},
            "cost": {"input": 0, "output": 0}, "release_date": "2025-08-05",
            "unknown_field": 1}}},
          "other": {"id": "other", "models": {}}
        }"#;
        let models = parse(body, &["groq"]).unwrap();
        assert_eq!(models.len(), 1);
        let model = &models["groq"][0];
        assert!(model.tool_call && model.reasoning && model.free);
        assert_eq!(model.context, Some(131_072));
        assert_eq!(model.output_limit, None);
    }
}
