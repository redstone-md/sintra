//! What watches need from the rest of Sintra.

use crate::watch::domain::source::Source;
use crate::watch::domain::watch::{Watch, WatchId};
use async_trait::async_trait;
use jiff::Timestamp;
use sintra_identity::Principal;
use sintra_shared::{DomainError, Origin, PrincipalId};

/// Which watches to list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WatchFilter {
    /// Only watches this principal made.
    pub owner: Option<PrincipalId>,
    /// Only watches that still check.
    pub active_only: bool,
}

/// Where watches are kept; `sintra.db` in production.
#[async_trait]
pub trait WatchStore: Send + Sync {
    /// Saves a new watch and returns it with its id.
    async fn insert(&self, watch: Watch) -> Result<Watch, DomainError>;

    /// Replaces a saved watch.
    async fn update(&self, watch: &Watch) -> Result<(), DomainError>;

    /// One watch.
    async fn get(&self, id: WatchId) -> Result<Option<Watch>, DomainError>;

    /// Watches matching `filter`, by id.
    async fn list(&self, filter: &WatchFilter) -> Result<Vec<Watch>, DomainError>;

    /// Deletes ended watches whose last change is older than `before`.
    async fn prune(&self, before: Timestamp) -> Result<usize, DomainError>;
}

/// Reads a source and extracts the part it names. Implemented over the
/// guarded web client, so private addresses stay out of reach.
#[async_trait]
pub trait WatchSource: Send + Sync {
    /// The extracted value as text.
    async fn read(&self, source: &Source) -> Result<String, DomainError>;
}

/// An agent turn a watch starts in the conversation it was asked in.
#[derive(Debug, Clone)]
pub struct WatchRun {
    /// The watch.
    pub watch: WatchId,
    /// Who the turn runs as: the creator, with roles from `acl.toml`.
    pub principal: Principal,
    /// People who will read or hear the answer.
    pub audience: usize,
    /// The conversation to answer in; `None` when the watch was made from
    /// the dashboard or the CLI, which reach the creator directly.
    pub origin: Option<Origin>,
    /// The note the agent answers; nobody wrote it.
    pub note: String,
}

/// Starts watch turns. A turn runs after the conversation's current one and
/// its answer goes where that conversation's answers go, spoken in a voice
/// room after what is being said there.
#[async_trait]
pub trait WatchTurns: Send + Sync {
    /// Queues the turn; it runs later, so this returns quickly.
    async fn start(&self, run: WatchRun) -> Result<(), DomainError>;
}
