//! What the scheduler needs from the rest of Sintra.

use crate::domain::job::{Job, JobId};
use crate::domain::target::Route;
use async_trait::async_trait;
use jiff::Timestamp;
use sintra_identity::Principal;
use sintra_shared::{DomainError, Origin, PrincipalId};

/// Which jobs to list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobFilter {
    /// Only jobs this principal owns or receives.
    pub person: Option<PrincipalId>,
    /// Only jobs waiting for a run.
    pub active_only: bool,
}

/// Where jobs are kept; `sintra.db` in production.
#[async_trait]
pub trait JobStore: Send + Sync {
    /// Saves a new job and returns it with its id.
    async fn insert(&self, job: Job) -> Result<Job, DomainError>;

    /// Replaces a saved job.
    async fn update(&self, job: &Job) -> Result<(), DomainError>;

    /// One job.
    async fn get(&self, id: JobId) -> Result<Option<Job>, DomainError>;

    /// Jobs matching `filter`, by id.
    async fn list(&self, filter: &JobFilter) -> Result<Vec<Job>, DomainError>;

    /// Deletes finished jobs whose last change is older than `before`.
    async fn prune(&self, before: Timestamp) -> Result<usize, DomainError>;
}

/// Sends a job's message along one route. Implemented over the running chat
/// channels; an error makes the scheduler try the next route.
#[async_trait]
pub trait DeliveryPort: Send + Sync {
    /// Delivers `text`, written or spoken as the route says.
    async fn deliver(&self, route: &Route, text: &str) -> Result<(), DomainError>;
}

/// An agent turn for an [`crate::JobKind::Task`].
#[derive(Debug, Clone)]
pub struct TaskRun {
    /// Who the turn runs as.
    pub principal: Principal,
    /// People who will read or hear the answer.
    pub audience: usize,
    /// Where the job was asked, for tools that act there.
    pub origin: Option<Origin>,
    /// The request.
    pub prompt: String,
}

/// Runs agent turns for scheduled tasks.
#[async_trait]
pub trait TaskPort: Send + Sync {
    /// The agent's answer to the task.
    async fn run(&self, task: TaskRun) -> Result<String, DomainError>;
}
