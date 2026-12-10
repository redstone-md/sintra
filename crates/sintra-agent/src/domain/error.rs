//! Why a turn ended without an answer.

use sintra_llm::ProviderError;

/// How a cancellable turn failed.
#[derive(Debug, thiserror::Error)]
pub enum TurnError {
    /// The caller cancelled the turn, for example with `/stop`; the history
    /// holds none of its messages.
    #[error("the turn was cancelled")]
    Cancelled,
    /// Every provider failed.
    #[error(transparent)]
    Provider(#[from] ProviderError),
}
