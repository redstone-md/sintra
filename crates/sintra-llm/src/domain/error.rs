//! Why a provider failed, which decides what the chain does next.

use sintra_shared::DomainError;

/// A provider failure, classified for the chain.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProviderError {
    /// HTTP 429 or a quota error: try the next provider.
    #[error("rate limited")]
    RateLimited,
    /// Network error, timeout, a broken stream or HTTP 5xx: retry briefly, then
    /// try the next provider.
    #[error("unavailable: {0}")]
    Unavailable(String),
    /// This provider cannot serve anyone until its config changes (HTTP 401, 403
    /// or 404: a missing key or retired model): try the next provider.
    #[error("misconfigured: {0}")]
    Misconfigured(String),
    /// The account has no money left (HTTP 402, an empty credit balance or an
    /// exhausted paid quota): try the next provider; it stays cooled down longest.
    #[error("billing: {0}")]
    Billing(String),
    /// The conversation does not fit the model's context window: another
    /// provider may have a larger one, and the agent trims history and retries.
    #[error("context overflow: {0}")]
    ContextOverflow(String),
    /// The request itself is malformed (HTTP 400 or 422): every provider would
    /// refuse it, so the chain stops.
    #[error("rejected: {0}")]
    Rejected(String),
}

impl ProviderError {
    /// Whether another provider might succeed with the same request.
    pub fn is_retryable(&self) -> bool {
        !matches!(self, Self::Rejected(_))
    }

    /// Short class name for logs and the API: `rate_limited`, `unavailable`,
    /// `misconfigured`, `billing`, `context_overflow` or `rejected`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::RateLimited => "rate_limited",
            Self::Unavailable(_) => "unavailable",
            Self::Misconfigured(_) => "misconfigured",
            Self::Billing(_) => "billing",
            Self::ContextOverflow(_) => "context_overflow",
            Self::Rejected(_) => "rejected",
        }
    }

    /// A message for people: the provider's own error text, never a key.
    pub fn detail(&self) -> String {
        match self {
            Self::RateLimited => "rate limited".to_owned(),
            Self::Unavailable(m)
            | Self::Misconfigured(m)
            | Self::Billing(m)
            | Self::ContextOverflow(m)
            | Self::Rejected(m) => m.clone(),
        }
    }
}

impl From<ProviderError> for DomainError {
    fn from(error: ProviderError) -> Self {
        match error {
            ProviderError::RateLimited => DomainError::unavailable("all providers rate limited"),
            ProviderError::Rejected(m) => DomainError::invalid(m),
            other => DomainError::unavailable(other.detail()),
        }
    }
}
