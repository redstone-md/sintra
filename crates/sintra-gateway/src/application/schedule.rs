//! The dashboard's view of the scheduler: every job, and cancelling one.

use crate::domain::error::GatewayError;
use crate::domain::schedule::{JobDto, ScheduleDto};
use sintra_scheduler::{JobId, Scheduler};
use std::sync::Arc;

/// `/schedule` use cases, as the owner who holds the gateway token.
pub struct ScheduleService {
    scheduler: Arc<Scheduler>,
}

impl ScheduleService {
    /// Creates the service.
    pub fn new(scheduler: Arc<Scheduler>) -> Self {
        Self { scheduler }
    }

    /// Every job, active ones first, then the most recent.
    pub async fn list(&self) -> Result<ScheduleDto, GatewayError> {
        let mut jobs = self.scheduler.list_all().await?;
        jobs.sort_by_key(|job| (!job.is_active(), job.next_run, std::cmp::Reverse(job.id)));
        Ok(ScheduleDto {
            enabled: self.scheduler.settings().enabled,
            jobs: jobs.iter().map(JobDto::from).collect(),
        })
    }

    /// Cancels an active job.
    pub async fn cancel(&self, id: i64) -> Result<JobDto, GatewayError> {
        let job = self.scheduler.cancel_any(JobId(id)).await?;
        Ok(JobDto::from(&job))
    }
}
