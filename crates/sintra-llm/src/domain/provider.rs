//! The port every LLM backend implements.

use crate::domain::message::{Message, ToolCall, ToolSpec};
use async_trait::async_trait;
use sintra_shared::DomainError;

/// A completion request, independent of the provider's wire format.
#[derive(Debug, Clone, Default)]
pub struct CompletionRequest {
    /// Conversation so far, system prompt first.
    pub messages: Vec<Message>,
    /// Tools the principal may use in this turn, already filtered by the ACL.
    pub tools: Vec<ToolSpec>,
    /// Upper bound on generated tokens; voice replies use a small value.
    pub max_tokens: u32,
}

/// The model's answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Completion {
    /// Generated text.
    pub text: String,
    /// Tool calls to run before the next completion.
    pub tool_calls: Vec<ToolCall>,
    /// Name of the provider that answered, for logs and metrics.
    pub provider: String,
}

/// Why a provider failed, which decides whether the chain moves on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderError {
    /// HTTP 429 or a quota error: try the next provider.
    RateLimited,
    /// Network error, timeout or HTTP 5xx: try the next provider.
    Unavailable(String),
    /// This provider cannot serve anyone until its config changes (HTTP 401, 402,
    /// 403 or 404: a missing key, unpaid account or retired model): try the next
    /// provider.
    Misconfigured(String),
    /// The request itself is malformed (HTTP 400 or 422): every provider would refuse
    /// it, so the chain stops.
    Rejected(String),
}

impl ProviderError {
    /// Whether another provider might succeed with the same request.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::RateLimited | Self::Unavailable(_) | Self::Misconfigured(_)
        )
    }
}

impl From<ProviderError> for DomainError {
    fn from(error: ProviderError) -> Self {
        match error {
            ProviderError::RateLimited => DomainError::unavailable("all providers rate limited"),
            ProviderError::Unavailable(m) | ProviderError::Misconfigured(m) => {
                DomainError::unavailable(m)
            }
            ProviderError::Rejected(m) => DomainError::invalid(m),
        }
    }
}

/// An LLM backend.
#[async_trait]
pub trait Provider: Send + Sync {
    /// Short name from the config, such as `nim` or `groq`.
    fn name(&self) -> &str;

    /// Runs one completion.
    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError>;
}
