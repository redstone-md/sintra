//! Runtime state that survives a restart: what a domain was doing when the
//! process stopped, such as the voice channel it sat in and its music queue.

use crate::domain::error::DomainError;
use async_trait::async_trait;
use std::time::Duration;

/// One saved value of a scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedState {
    /// The key within its scope, such as a guild id.
    pub key: String,
    /// The value as its owner encoded it, usually JSON.
    pub value: String,
    /// How long ago it was saved.
    pub age: Duration,
}

/// Small key-value records grouped by scope (`voice`, `model`, ...). Values
/// are opaque text: each domain encodes and validates its own.
#[async_trait]
pub trait StateStore: Send + Sync {
    /// The values of `scope` saved at most `max_age` ago; older ones are
    /// deleted. `None` keeps every value.
    async fn load(
        &self,
        scope: &str,
        max_age: Option<Duration>,
    ) -> Result<Vec<SavedState>, DomainError>;

    /// Replaces the value of `key` in `scope`.
    async fn save(&self, scope: &str, key: &str, value: String) -> Result<(), DomainError>;

    /// Forgets `key` in `scope`; an unknown key is not an error.
    async fn remove(&self, scope: &str, key: &str) -> Result<(), DomainError>;
}
