//! One provider over HTTP, in either wire format, whole or streamed.

use crate::domain::error::ProviderError;
use crate::domain::message::ToolCall;
use crate::domain::provider::{Completion, CompletionRequest, KeyLookup, OnDelta, Provider, Usage};
use crate::infrastructure::stream::{self, StreamState};
use crate::infrastructure::wire::status_error;
use crate::infrastructure::{anthropic, anthropic_stream, openai, openai_stream};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_config::{ProviderConfig, ProviderKind};
use std::sync::Arc;
use std::time::Duration;

/// What either wire format yields.
pub(crate) struct Reply {
    pub(crate) text: String,
    pub(crate) tool_calls: Vec<ToolCall>,
    pub(crate) model: Option<String>,
    pub(crate) usage: Option<Usage>,
}

impl Reply {
    /// The completion as `provider` reports it; `model` stands in when the
    /// reply names none.
    pub(crate) fn into_completion(self, provider: &str, model: &str) -> Completion {
        Completion {
            text: self.text,
            tool_calls: self.tool_calls,
            provider: provider.to_owned(),
            model: self.model.unwrap_or_else(|| model.to_owned()),
            usage: self.usage,
            malformed_tool_markup: false,
        }
    }
}

/// A provider from `sintra.toml`, speaking its configured protocol.
pub struct HttpProvider {
    config: ProviderConfig,
    keys: Arc<dyn KeyLookup>,
    client: reqwest::Client,
    idle_timeout: Duration,
}

impl HttpProvider {
    /// Longest silence inside a stream before it counts as dead. Anthropic
    /// pings every few seconds; reasoning models may think quietly for a while.
    pub const DEFAULT_IDLE_TIMEOUT: Duration = Duration::from_secs(90);

    /// Upper bound on a whole streamed answer, replacing the client's shorter
    /// timeout, which is meant for answers that arrive in one piece.
    pub(crate) const STREAM_TIMEOUT: Duration = Duration::from_secs(600);

    /// Creates the provider; the key is looked up on every request.
    pub fn new(config: ProviderConfig, keys: Arc<dyn KeyLookup>, client: reqwest::Client) -> Self {
        Self {
            config,
            keys,
            client,
            idle_timeout: Self::DEFAULT_IDLE_TIMEOUT,
        }
    }

    /// Replaces the stream idle timeout.
    pub fn with_idle_timeout(mut self, idle_timeout: Duration) -> Self {
        self.idle_timeout = idle_timeout;
        self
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

    /// Only OpenAI itself documents `prompt_cache_key`.
    fn accepts_prompt_cache_key(&self) -> bool {
        reqwest::Url::parse(&self.config.base_url)
            .is_ok_and(|url| url.host_str() == Some("api.openai.com"))
    }

    fn body(&self, request: &CompletionRequest, streamed: bool) -> Value {
        let model = &self.config.model;
        let mut body = match self.config.kind {
            // Never sent: `send` refuses this kind.
            ProviderKind::OpenaiCompatible | ProviderKind::Chatgpt => {
                openai::body(model, request, self.accepts_prompt_cache_key())
            }
            ProviderKind::Anthropic => anthropic::body(model, request),
        };
        if streamed {
            body["stream"] = json!(true);
            if self.config.kind == ProviderKind::OpenaiCompatible {
                body["stream_options"] = json!({ "include_usage": true });
            }
        }
        body
    }

    async fn send(&self, body: &Value, streamed: bool) -> Result<reqwest::Response, ProviderError> {
        if self.config.kind == ProviderKind::Chatgpt {
            return Err(ProviderError::Misconfigured(
                "a ChatGPT account is served by ChatgptProvider".into(),
            ));
        }
        let key = self.key()?;
        let base = self.config.base_url.trim_end_matches('/');
        let builder = match self.config.kind {
            ProviderKind::OpenaiCompatible | ProviderKind::Chatgpt => {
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
        let builder = if streamed {
            builder.timeout(Self::STREAM_TIMEOUT)
        } else {
            builder
        };
        builder
            .json(body)
            .send()
            .await
            .map_err(|e| ProviderError::Unavailable(e.without_url().to_string()))
    }

    /// Reads a whole JSON answer, or the error it carries.
    async fn read_whole(&self, response: reqwest::Response) -> Result<Reply, ProviderError> {
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|e| ProviderError::Unavailable(e.without_url().to_string()))?;
        if !status.is_success() {
            return Err(status_error(status, &text));
        }
        let json: Value = serde_json::from_str(&text)
            .map_err(|e| ProviderError::Unavailable(format!("invalid JSON: {e}")))?;
        match self.config.kind {
            ProviderKind::OpenaiCompatible | ProviderKind::Chatgpt => openai::parse(&json),
            ProviderKind::Anthropic => anthropic::parse(&json),
        }
    }

    async fn read_stream(
        &self,
        response: reqwest::Response,
        on_delta: &OnDelta<'_>,
    ) -> Result<Reply, ProviderError> {
        let mut state = StreamState::new(on_delta);
        let kind = self.config.kind;
        let marker = stream::drive(response, self.idle_timeout, |event, data| match kind {
            ProviderKind::OpenaiCompatible | ProviderKind::Chatgpt => {
                openai_stream::apply(&mut state, data)
            }
            ProviderKind::Anthropic => anthropic_stream::apply(&mut state, event, data),
        })
        .await?;
        state.finish(marker)
    }

    fn completion(&self, reply: Reply) -> Completion {
        reply.into_completion(&self.config.name, &self.config.model)
    }
}

#[async_trait]
impl Provider for HttpProvider {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn model(&self) -> &str {
        &self.config.model
    }

    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        let response = self.send(&self.body(request, false), false).await?;
        let reply = self.read_whole(response).await?;
        Ok(self.completion(reply))
    }

    async fn stream(
        &self,
        request: &CompletionRequest,
        on_delta: &OnDelta<'_>,
    ) -> Result<Completion, ProviderError> {
        let response = self.send(&self.body(request, true), true).await?;
        let is_sse = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.starts_with("text/event-stream"));
        if is_sse && response.status().is_success() {
            let reply = self.read_stream(response, on_delta).await?;
            return Ok(self.completion(reply));
        }
        // A server that ignores `stream` answers in one piece; one that
        // refuses it rejects the request, and is asked again without it.
        let reply = match self.read_whole(response).await {
            Err(ProviderError::Rejected(reason)) => {
                tracing::debug!(provider = %self.config.name, %reason, "streaming refused");
                let response = self.send(&self.body(request, false), false).await?;
                self.read_whole(response).await?
            }
            other => other?,
        };
        if !reply.text.is_empty() {
            on_delta(&reply.text);
        }
        Ok(self.completion(reply))
    }
}
