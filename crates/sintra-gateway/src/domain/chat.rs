//! The `/chat` and `/providers/test` payloads.

use serde::{Deserialize, Serialize};
use sintra_agent::AgentReply;
use sintra_llm::ProviderError;

/// `POST /chat` body.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatRequest {
    /// Session from an earlier reply; omitted for a new one.
    #[serde(default)]
    pub session: Option<String>,
    /// The message.
    pub message: String,
}

/// `POST /chat` response.
#[derive(Debug, Clone, Serialize)]
pub struct ChatResponse {
    /// Session to send with the next message.
    pub session: String,
    /// The agent's answer and tool steps.
    #[serde(flatten)]
    pub reply: AgentReply,
    /// Wall time of the turn.
    pub elapsed_ms: u64,
}

/// `POST /providers/test` response.
#[derive(Debug, Clone, Serialize)]
pub struct ProviderTestResult {
    /// The provider answered.
    pub ok: bool,
    /// Time to the answer or the failure.
    pub latency_ms: u64,
    /// The provider's reply text.
    pub reply: Option<String>,
    /// Why it failed.
    pub error: Option<ProviderTestError>,
}

/// A failed test, classified like the chain does.
#[derive(Debug, Clone, Serialize)]
pub struct ProviderTestError {
    /// `rate_limited`, `unavailable`, `misconfigured` or `rejected`.
    pub kind: &'static str,
    /// Details from the provider.
    pub message: String,
}

impl From<ProviderError> for ProviderTestError {
    fn from(error: ProviderError) -> Self {
        let (kind, message) = match error {
            ProviderError::RateLimited => ("rate_limited", "rate limited".to_owned()),
            ProviderError::Unavailable(m) => ("unavailable", m),
            ProviderError::Misconfigured(m) => ("misconfigured", m),
            ProviderError::Rejected(m) => ("rejected", m),
        };
        Self { kind, message }
    }
}
