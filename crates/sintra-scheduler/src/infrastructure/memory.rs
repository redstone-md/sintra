//! Jobs in memory, for tests and runs without a database.

use crate::domain::job::{Job, JobId};
use crate::domain::ports::{JobFilter, JobStore};
use async_trait::async_trait;
use jiff::Timestamp;
use sintra_shared::DomainError;
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

/// A [`JobStore`] that forgets everything on restart.
#[derive(Default)]
pub struct MemoryJobs {
    jobs: Mutex<BTreeMap<JobId, Job>>,
}

impl MemoryJobs {
    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<JobId, Job>> {
        self.jobs.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether `job` passes `filter`.
fn matches(job: &Job, filter: &JobFilter) -> bool {
    (!filter.active_only || job.is_active())
        && filter.person.as_ref().is_none_or(|p| job.belongs_to(p))
}

#[async_trait]
impl JobStore for MemoryJobs {
    async fn insert(&self, mut job: Job) -> Result<Job, DomainError> {
        let mut jobs = self.lock();
        job.id = JobId(jobs.keys().next_back().map_or(1, |id| id.0 + 1));
        jobs.insert(job.id, job.clone());
        Ok(job)
    }

    async fn update(&self, job: &Job) -> Result<(), DomainError> {
        self.lock().insert(job.id, job.clone());
        Ok(())
    }

    async fn get(&self, id: JobId) -> Result<Option<Job>, DomainError> {
        Ok(self.lock().get(&id).cloned())
    }

    async fn list(&self, filter: &JobFilter) -> Result<Vec<Job>, DomainError> {
        Ok(self
            .lock()
            .values()
            .filter(|job| matches(job, filter))
            .cloned()
            .collect())
    }

    async fn prune(&self, before: Timestamp) -> Result<usize, DomainError> {
        let mut jobs = self.lock();
        let old = jobs.len();
        jobs.retain(|_, job| job.is_active() || job.last_run.unwrap_or(job.created_at) >= before);
        Ok(old - jobs.len())
    }
}
