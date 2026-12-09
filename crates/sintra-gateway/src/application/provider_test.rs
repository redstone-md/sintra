//! Checks one provider with a tiny prompt.

use crate::domain::chat::ProviderTestResult;
use crate::domain::error::GatewayError;
use sintra_config::ProviderConfig;
use sintra_llm::{CompletionRequest, LiveChain, Message, Role};
use std::sync::Arc;
use std::time::Instant;

/// `/providers/test` use case.
pub struct ProviderTestService {
    chain: Arc<LiveChain>,
}

impl ProviderTestService {
    /// Creates the service over the chain's provider factory.
    pub fn new(chain: Arc<LiveChain>) -> Self {
        Self { chain }
    }

    /// Sends a one-word prompt to `config`, saved or not.
    pub async fn test(&self, config: ProviderConfig) -> Result<ProviderTestResult, GatewayError> {
        config.validate().map_err(GatewayError::InvalidConfig)?;
        let provider = self.chain.factory().provider(&config);
        let request = CompletionRequest {
            messages: vec![
                Message::text(Role::System, "Reply with the single word OK."),
                Message::text(Role::User, "ping"),
            ],
            tools: Vec::new(),
            max_tokens: 0,
            forbid_tool_calls: false,
        };
        let started = Instant::now();
        let result = provider.complete(&request).await;
        let latency_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        Ok(match result {
            Ok(completion) => ProviderTestResult {
                ok: true,
                latency_ms,
                reply: Some(completion.text.trim().chars().take(200).collect()),
                error: None,
            },
            Err(error) => ProviderTestResult {
                ok: false,
                latency_ms,
                reply: None,
                error: Some(error.into()),
            },
        })
    }
}
