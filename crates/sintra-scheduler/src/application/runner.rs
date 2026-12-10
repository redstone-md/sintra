//! The task that runs jobs: it sleeps until the next one is due or a job
//! changes, never polling every second.

use crate::application::service::Scheduler;
use crate::domain::ports::TaskPort;
use jiff::{SignedDuration, Timestamp};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

/// Longest sleep between checks. Tokio's timers follow the monotonic clock,
/// so a wall-clock jump (NTP after a cold boot on a Pi without an RTC, a
/// suspended host) is noticed within this time.
const MAX_SLEEP: Duration = Duration::from_secs(600);
/// How long finished jobs stay listed before they are deleted.
const KEEP_FINISHED: SignedDuration = SignedDuration::from_hours(24 * 7);

/// Runs due jobs of a [`Scheduler`]; agent tasks go through `tasks`.
pub struct SchedulerRunner {
    pub(crate) scheduler: Arc<Scheduler>,
    pub(crate) tasks: Option<Arc<dyn TaskPort>>,
}

impl SchedulerRunner {
    /// A runner; without `tasks` an agent task delivers an error note.
    pub fn new(scheduler: Arc<Scheduler>, tasks: Option<Arc<dyn TaskPort>>) -> Self {
        Self { scheduler, tasks }
    }

    /// Runs until `stop` completes. The first pass handles jobs that fell
    /// due while Sintra was down, under the catch-up rules of
    /// [`Self::tick`].
    pub async fn run(self, stop: impl Future<Output = ()>) {
        tokio::pin!(stop);
        if !self.scheduler.settings.enabled {
            tracing::info!("scheduler disabled");
            stop.await;
            return;
        }
        match self
            .scheduler
            .store
            .prune(Timestamp::now() - KEEP_FINISHED)
            .await
        {
            Ok(0) => {}
            Ok(pruned) => tracing::info!(pruned, "deleted old finished jobs"),
            Err(error) => tracing::warn!(%error, "cannot prune finished jobs"),
        }
        loop {
            let now = Timestamp::now();
            let wait = self.tick(now).await.map_or(MAX_SLEEP, |next| {
                Duration::try_from(next - now)
                    .unwrap_or(Duration::ZERO)
                    .min(MAX_SLEEP)
            });
            tokio::select! {
                () = &mut stop => return,
                () = tokio::time::sleep(wait) => {}
                () = self.scheduler.wake.notified() => {}
            }
        }
    }

    /// Runs every active job due at `now` and returns the next due time.
    ///
    /// Catch-up rules: a job late by at most `grace` runs now. A later
    /// one-shot job is marked missed and its recipient told; a later
    /// repeating job skips the missed runs and waits for its next one.
    pub async fn tick(&self, now: Timestamp) -> Option<Timestamp> {
        let jobs = match self.scheduler.active_jobs().await {
            Ok(jobs) => jobs,
            Err(error) => {
                tracing::warn!(%error, "cannot read the jobs");
                return None;
            }
        };
        let mut next: Option<Timestamp> = None;
        for job in jobs {
            let job = match job.next_run {
                Some(due) if due <= now => self.fire(job, due, now).await,
                _ => job,
            };
            if job.is_active() {
                next = match (next, job.next_run) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
            }
        }
        next
    }
}
