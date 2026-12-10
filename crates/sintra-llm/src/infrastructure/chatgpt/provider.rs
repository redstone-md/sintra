//! The Codex backend behind the provider port.

use crate::domain::error::ProviderError;
use crate::domain::provider::{Completion, CompletionRequest, OnDelta, Provider};
use crate::infrastructure::chatgpt::oauth::ORIGINATOR;
use crate::infrastructure::chatgpt::session::ChatgptSession;
use crate::infrastructure::chatgpt::{responses, responses_stream};
use crate::infrastructure::http::HttpProvider;
use crate::infrastructure::stream::{self, StreamState};
use crate::infrastructure::wire::status_error;
use async_trait::async_trait;
use reqwest::StatusCode;
use serde_json::Value;
use sintra_config::{ChatgptTokens, ProviderConfig, ProviderKind};
use std::sync::Arc;

/// A `chatgpt` provider from `sintra.toml`. Requests always go to
/// [`ProviderKind::CHATGPT_BASE_URL`], whatever the config says, so the
/// account's tokens cannot be sent elsewhere.
pub struct ChatgptProvider {
    config: ProviderConfig,
    session: Arc<ChatgptSession>,
    client: reqwest::Client,
}

impl ChatgptProvider {
    /// Creates the provider over the signed-in session.
    pub fn new(
        config: ProviderConfig,
        session: Arc<ChatgptSession>,
        client: reqwest::Client,
    ) -> Self {
        Self {
            config,
            session,
            client,
        }
    }

    async fn send(
        &self,
        body: &Value,
        tokens: &ChatgptTokens,
    ) -> Result<reqwest::Response, ProviderError> {
        self.client
            .post(format!("{}/responses", ProviderKind::CHATGPT_BASE_URL))
            .bearer_auth(&tokens.access_token)
            .header("chatgpt-account-id", &tokens.account_id)
            .header("OpenAI-Beta", "responses=experimental")
            .header("originator", ORIGINATOR)
            .header(reqwest::header::ACCEPT, "text/event-stream")
            .timeout(HttpProvider::STREAM_TIMEOUT)
            .json(body)
            .send()
            .await
            .map_err(|e| ProviderError::Unavailable(e.without_url().to_string()))
    }
}

#[async_trait]
impl Provider for ChatgptProvider {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn model(&self) -> &str {
        &self.config.model
    }

    /// The backend only streams, so a whole completion is a stream nobody
    /// watches.
    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        self.stream(request, &|_| {}).await
    }

    async fn stream(
        &self,
        request: &CompletionRequest,
        on_delta: &OnDelta<'_>,
    ) -> Result<Completion, ProviderError> {
        let body = responses::body(&self.config.model, request);
        let tokens = self.session.current().await?;
        let mut response = self.send(&body, &tokens).await?;
        if response.status() == StatusCode::UNAUTHORIZED {
            let tokens = self.session.after_rejection(&tokens.access_token).await?;
            response = self.send(&body, &tokens).await?;
        }
        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            return Err(status_error(status, &text));
        }
        let mut state = StreamState::new(on_delta);
        let marker = stream::drive(response, HttpProvider::DEFAULT_IDLE_TIMEOUT, |_, data| {
            responses_stream::apply(&mut state, data)
        })
        .await?;
        let reply = state.finish(marker)?;
        Ok(reply.into_completion(&self.config.name, &self.config.model))
    }
}
