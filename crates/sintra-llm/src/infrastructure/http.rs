//! One provider over HTTP, in either wire format.

use crate::domain::message::ToolCall;
use crate::domain::provider::{
    Completion, CompletionRequest, KeyLookup, Provider, ProviderError, Usage,
};
use crate::infrastructure::wire::status_error;
use crate::infrastructure::{anthropic, openai};
use async_trait::async_trait;
use sintra_config::{ProviderConfig, ProviderKind};
use std::sync::Arc;

/// What either wire format yields.
pub(crate) struct Reply {
    pub(crate) text: String,
    pub(crate) tool_calls: Vec<ToolCall>,
    pub(crate) model: Option<String>,
    pub(crate) usage: Option<Usage>,
}

/// A provider from `sintra.toml`, speaking its configured protocol.
pub struct HttpProvider {
    config: ProviderConfig,
    keys: Arc<dyn KeyLookup>,
    client: reqwest::Client,
}

impl HttpProvider {
    /// Creates the provider; the key is looked up on every request.
    pub fn new(config: ProviderConfig, keys: Arc<dyn KeyLookup>, client: reqwest::Client) -> Self {
        Self {
            config,
            keys,
            client,
        }
    }

    fn key(&self) -> Result<Option<String>, ProviderError> {
        match &self.config.api_key_env {
            None => Ok(None),
            Some(name) => self
                .keys
                .key(name)
                .map(Some)
                .ok_or_else(|| ProviderError::Misconfigured(format!("key {name} is not set"))),
        }
    }

    fn request(&self, key: Option<String>, body: &serde_json::Value) -> reqwest::RequestBuilder {
        let base = self.config.base_url.trim_end_matches('/');
        let builder = match self.config.kind {
            ProviderKind::OpenaiCompatible => {
                let builder = self.client.post(format!("{base}/chat/completions"));
                match key {
                    Some(key) => builder.bearer_auth(key),
                    None => builder,
                }
            }
            ProviderKind::Anthropic => {
                let builder = self
                    .client
                    .post(format!("{base}/messages"))
                    .header("anthropic-version", "2023-06-01");
                match key {
                    Some(key) => builder.header("x-api-key", key),
                    None => builder,
                }
            }
        };
        builder.json(body)
    }
}

#[async_trait]
impl Provider for HttpProvider {
    fn name(&self) -> &str {
        &self.config.name
    }

    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        let key = self.key()?;
        let model = &self.config.model;
        let body = match self.config.kind {
            ProviderKind::OpenaiCompatible => openai::body(model, request),
            ProviderKind::Anthropic => anthropic::body(model, request),
        };
        let response = self
            .request(key, &body)
            .send()
            .await
            .map_err(|e| ProviderError::Unavailable(e.without_url().to_string()))?;
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|e| ProviderError::Unavailable(e.without_url().to_string()))?;
        if !status.is_success() {
            return Err(status_error(status, &text));
        }
        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| ProviderError::Unavailable(format!("invalid JSON: {e}")))?;
        let reply = match self.config.kind {
            ProviderKind::OpenaiCompatible => openai::parse(&json)?,
            ProviderKind::Anthropic => anthropic::parse(&json)?,
        };
        Ok(Completion {
            text: reply.text,
            tool_calls: reply.tool_calls,
            provider: self.config.name.clone(),
            model: reply.model.unwrap_or_else(|| model.clone()),
            usage: reply.usage,
        })
    }
}
