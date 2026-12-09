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
    /// Offer the tools but forbid calling them, to force a text answer. The tool
    /// definitions stay because providers reject tool history without them.
    pub forbid_tool_calls: bool,
}

/// Tokens billed for one completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
pub struct Usage {
    /// Prompt tokens.
    pub input_tokens: u32,
    /// Generated tokens.
    pub output_tokens: u32,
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
    /// Model that answered, as the provider reports it.
    pub model: String,
    /// Token counts, when the provider reports them.
    pub usage: Option<Usage>,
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

    /// Short class name for logs and the API: `rate_limited`, `unavailable`,
    /// `misconfigured` or `rejected`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::RateLimited => "rate_limited",
            Self::Unavailable(_) => "unavailable",
            Self::Misconfigured(_) => "misconfigured",
            Self::Rejected(_) => "rejected",
        }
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

/// Finds provider keys by name; implemented over the environment and the
/// secrets file, and read on every request so a new key applies at once.
pub trait KeyLookup: Send + Sync {
    /// The key, or `None` when it is not set.
    fn key(&self, name: &str) -> Option<String>;
}

/// An LLM backend.
#[async_trait]
pub trait Provider: Send + Sync {
    /// Short name from the config, such as `nim` or `groq`.
    fn name(&self) -> &str;

    /// Runs one completion.
    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError>;
}
