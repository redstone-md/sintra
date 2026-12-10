//! Why a watch request was refused.

use sintra_shared::{DomainError, ErrorKind};

/// A watch failure. Messages are English, for logs and the model.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WatchError {
    /// `[watch] enabled = false`.
    #[error("watches are turned off")]
    Disabled,
    /// An argument could not be used.
    #[error("{0}")]
    Invalid(String),
    /// The person has as many active watches as `max_active`.
    #[error("too many active watches: at most {0} per person")]
    TooMany(usize),
    /// The source could not be read or extracted at creation.
    #[error("cannot read the source: {0}")]
    Source(String),
    /// No watch with that id belongs to the caller.
    #[error("no such watch")]
    NotFound,
    /// The watch store failed.
    #[error("storage failed: {0}")]
    Storage(String),
}

impl From<DomainError> for WatchError {
    fn from(error: DomainError) -> Self {
        Self::Storage(error.message().to_owned())
    }
}

impl From<WatchError> for DomainError {
    fn from(error: WatchError) -> Self {
        let kind = match &error {
            WatchError::Disabled | WatchError::Storage(_) | WatchError::Source(_) => {
                ErrorKind::Unavailable
            }
            WatchError::Invalid(_) | WatchError::TooMany(_) => ErrorKind::Invalid,
            WatchError::NotFound => ErrorKind::NotFound,
        };
        DomainError::new(kind, error.to_string())
    }
}
