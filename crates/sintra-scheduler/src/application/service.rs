//! Creating, listing and cancelling jobs under the ACL.

use crate::application::access::{OTHERS_CAPABILITY, require};
use crate::application::requester::Requester;
use crate::application::routes::{Recipient, reaches_platform, routes};
use crate::domain::error::ScheduleError;
use crate::domain::job::{Job, JobId, JobKind, JobState, Owner};
use crate::domain::ports::{DeliveryPort, JobFilter, JobStore};
use crate::domain::schedule::Schedule;
use crate::domain::target::{DeliverTo, Route, Spot};
use crate::domain::zone::Zone;
use jiff::Timestamp;
use sintra_identity::{Directory, ToolGate};
use sintra_shared::PrincipalId;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Notify;

/// The `[scheduler]` settings the service applies.
#[derive(Debug, Clone)]
pub struct SchedulerSettings {
    /// When false every request is refused and nothing runs.
    pub enabled: bool,
    /// How late a job may still run after a restart or a pause.
    pub grace: Duration,
    /// Active jobs one person may own.
    pub max_jobs_per_person: usize,
    /// The zone for people whose `acl.toml` entry names none.
    pub zone: Zone,
}

impl Default for SchedulerSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            grace: Duration::from_secs(300),
            max_jobs_per_person: 50,
            zone: Zone::system(),
        }
    }
}

/// A job to create, before it has an id or a next run.
#[derive(Debug, Clone)]
pub struct Plan {
    /// What it does.
    pub kind: JobKind,
    /// When.
    pub schedule: Schedule,
    /// The zone its times are read in.
    pub zone: Zone,
    /// Where it reports.
    pub deliver_to: DeliverTo,
    /// Someone else it is for; `None` for the caller.
    pub recipient: Option<PrincipalId>,
}

/// The scheduler's use cases. Shared by the tools, the chat commands, the
/// fast path and the dashboard; the [`crate::SchedulerRunner`] runs the jobs.
pub struct Scheduler {
    pub(crate) store: Arc<dyn JobStore>,
    pub(crate) delivery: Arc<dyn DeliveryPort>,
    pub(crate) gate: ToolGate,
    pub(crate) directory: Directory,
    pub(crate) settings: SchedulerSettings,
    pub(crate) wake: Notify,
}

impl Scheduler {
    /// Creates the service; `gate` and `directory` come from `acl.toml`.
    pub fn new(
        store: Arc<dyn JobStore>,
        delivery: Arc<dyn DeliveryPort>,
        gate: ToolGate,
        directory: Directory,
        settings: SchedulerSettings,
    ) -> Self {
        Self {
            store,
            delivery,
            gate,
            directory,
            settings,
            wake: Notify::new(),
        }
    }

    /// The settings in force.
    pub fn settings(&self) -> &SchedulerSettings {
        &self.settings
    }

    /// The zone for a request: `explicit` when given, else the person's
    /// `timezone` from `acl.toml`, else `[scheduler] timezone`.
    pub fn zone_for(
        &self,
        requester: &Requester,
        explicit: Option<&str>,
    ) -> Result<Zone, ScheduleError> {
        if let Some(name) = explicit.map(str::trim).filter(|n| !n.is_empty()) {
            return Zone::parse(name);
        }
        let personal = self
            .directory
            .person(&requester.principal.id)
            .and_then(|p| p.timezone.as_deref())
            .and_then(|name| match Zone::parse(name) {
                Ok(zone) => Some(zone),
                Err(_) => {
                    tracing::warn!(person = %requester.principal.id, "acl.toml timezone is not an IANA zone");
                    None
                }
            });
        Ok(personal.unwrap_or_else(|| self.settings.zone.clone()))
    }

    /// Validates and saves a job, then wakes the runner.
    pub async fn create(&self, requester: &Requester, plan: Plan) -> Result<Job, ScheduleError> {
        self.ensure_enabled()?;
        let me = &requester.principal.id;
        let recipient = plan.recipient.unwrap_or_else(|| me.clone());
        if &recipient != me {
            require(&self.gate, requester, OTHERS_CAPABILITY)?;
            if self.directory.person(&recipient).is_none() {
                return Err(ScheduleError::Invalid(format!(
                    "no person {recipient} in acl.toml"
                )));
            }
        }
        let filter = JobFilter {
            person: Some(me.clone()),
            active_only: true,
        };
        let owned = self.store.list(&filter).await?;
        let max = self.settings.max_jobs_per_person;
        if owned.iter().filter(|j| &j.owner.id == me).count() >= max {
            return Err(ScheduleError::TooMany(max));
        }
        let now = Timestamp::now();
        let next = plan
            .schedule
            .first(now, &plan.zone)
            .ok_or(ScheduleError::InThePast)?;
        let job = Job {
            id: JobId(0),
            owner: Owner::from(&requester.principal),
            recipient,
            kind: plan.kind,
            schedule: plan.schedule,
            zone: plan.zone,
            spot: Spot::from(requester.origin.as_ref()),
            deliver_to: plan.deliver_to,
            locale: requester.principal.locale,
            audience: requester.audience,
            created_at: now,
            next_run: Some(next),
            last_run: None,
            state: JobState::Active,
        };
        if !reaches_platform(&self.routes(&job), job.deliver_to) {
            return Err(ScheduleError::Invalid(format!(
                "{} cannot be reached by {:?}: no such account in acl.toml",
                job.recipient, job.deliver_to
            )));
        }
        let job = self.store.insert(job).await?;
        self.wake.notify_one();
        Ok(job)
    }

    /// The caller's active jobs of the given kinds (`timer`, `alarm`,
    /// `reminder`, `task`; empty for all), soonest first.
    pub async fn list(
        &self,
        requester: &Requester,
        kinds: &[&str],
    ) -> Result<Vec<Job>, ScheduleError> {
        let filter = JobFilter {
            person: Some(requester.principal.id.clone()),
            active_only: true,
        };
        let mut jobs: Vec<Job> = self
            .store
            .list(&filter)
            .await?
            .into_iter()
            .filter(|j| kinds.is_empty() || kinds.contains(&j.kind.name()))
            .collect();
        jobs.sort_by_key(|j| j.next_run);
        Ok(jobs)
    }

    /// Every job, finished ones included, for the dashboard.
    pub async fn list_all(&self) -> Result<Vec<Job>, ScheduleError> {
        Ok(self.store.list(&JobFilter::default()).await?)
    }

    /// Cancels the caller's job `id`; someone else's only with
    /// `remind.others`.
    pub async fn cancel(&self, requester: &Requester, id: JobId) -> Result<Job, ScheduleError> {
        let job = self.store.get(id).await?.ok_or(ScheduleError::NotFound)?;
        if !job.belongs_to(&requester.principal.id) {
            require(&self.gate, requester, OTHERS_CAPABILITY)
                .map_err(|_| ScheduleError::NotFound)?;
        }
        self.finish(job).await
    }

    /// Cancels any job, for the dashboard owner.
    pub async fn cancel_any(&self, id: JobId) -> Result<Job, ScheduleError> {
        let job = self.store.get(id).await?.ok_or(ScheduleError::NotFound)?;
        self.finish(job).await
    }

    async fn finish(&self, mut job: Job) -> Result<Job, ScheduleError> {
        if !job.is_active() {
            return Err(ScheduleError::NotFound);
        }
        job.finish(JobState::Cancelled);
        self.store.update(&job).await?;
        self.wake.notify_one();
        Ok(job)
    }

    pub(crate) fn ensure_enabled(&self) -> Result<(), ScheduleError> {
        if self.settings.enabled {
            Ok(())
        } else {
            Err(ScheduleError::Disabled)
        }
    }

    /// The routes of `job`, best first.
    pub(crate) fn routes(&self, job: &Job) -> Vec<Route> {
        routes(&self.directory, &Recipient::of(job), job.deliver_to)
    }

    /// Sends `text` along the first route that works and returns it.
    pub(crate) async fn deliver(&self, routes: &[Route], text: &str) -> Option<Route> {
        for route in routes {
            match self.delivery.deliver(route, text).await {
                Ok(()) => return Some(route.clone()),
                Err(error) => {
                    tracing::info!(?route, error = %error.message(), "delivery failed; trying the next route");
                }
            }
        }
        None
    }
}
