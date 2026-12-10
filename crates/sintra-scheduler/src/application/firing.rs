//! Running one due job: its message, its delivery and its next run.

use crate::application::runner::SchedulerRunner;
use crate::application::service::Scheduler;
use crate::domain::error::ScheduleError;
use crate::domain::job::{Job, JobKind, JobState};
use crate::domain::ports::{JobFilter, TaskPort, TaskRun};
use crate::domain::text::{self, pick};
use jiff::Timestamp;
use sintra_shared::Origin;
use std::sync::Arc;

impl Scheduler {
    /// Every active job.
    pub(crate) async fn active_jobs(&self) -> Result<Vec<Job>, ScheduleError> {
        let filter = JobFilter {
            person: None,
            active_only: true,
        };
        Ok(self.store.list(&filter).await?)
    }

    async fn save(&self, job: &Job) {
        if let Err(error) = self.store.update(job).await {
            tracing::warn!(job = %job.id, %error, "cannot save a job");
        }
    }

    /// Delivers `text` for `job`, logging when no route works.
    pub(crate) async fn announce(&self, job: &Job, text: &str) {
        let routes = self.routes(job);
        match self.deliver(&routes, text).await {
            Some(route) => {
                tracing::info!(job = %job.id, spoken = route.is_spoken(), "job delivered")
            }
            None => {
                tracing::warn!(job = %job.id, routes = routes.len(), "no route delivered a job")
            }
        }
    }
}

impl SchedulerRunner {
    /// Runs `job`, due at `due`, at `now`. The next run is saved before the
    /// delivery, so a crash mid-delivery never repeats a reminder.
    pub(crate) async fn fire(&self, mut job: Job, due: Timestamp, now: Timestamp) -> Job {
        let scheduler = &self.scheduler;
        let late = now - due;
        if late > jiff::SignedDuration::try_from(scheduler.settings.grace).unwrap_or_default() {
            if job.schedule.repeats() {
                tracing::info!(job = %job.id, "skipping runs missed while stopped");
                job.advance(now);
                scheduler.save(&job).await;
            } else {
                job.finish(JobState::Missed);
                scheduler.save(&job).await;
                scheduler.announce(&job, &text::missed(&job, due)).await;
            }
            return job;
        }
        let fired = job.clone();
        job.last_run = Some(now);
        job.advance(now);
        scheduler.save(&job).await;
        match &fired.kind {
            JobKind::Task { prompt } => {
                let run = self.task_run(&fired, prompt.clone());
                let scheduler = self.scheduler.clone();
                let tasks = self.tasks.clone();
                // An agent turn takes seconds; other jobs must not wait for it.
                tokio::spawn(async move {
                    let answer = run_task(tasks, run, fired.locale).await;
                    scheduler.announce(&fired, &answer).await;
                });
            }
            _ => {
                scheduler
                    .announce(&fired, &text::announcement(&fired, now))
                    .await
            }
        }
        job
    }

    /// The turn for a task: as its recipient, with roles read again from
    /// `acl.toml` when they are listed there.
    fn task_run(&self, job: &Job, prompt: String) -> TaskRun {
        let directory = &self.scheduler.directory;
        let mut principal = job.owner.principal(job.locale);
        if let Some(person) = directory.person(&job.owner.id) {
            principal.roles = person.roles.clone();
        }
        let origin = match (&job.spot.channel, &job.spot.conversation, &job.spot.sender) {
            (Some(channel), Some(conversation), Some(sender)) => Some(Origin {
                channel: channel.clone(),
                conversation: conversation.clone(),
                sender: sender.clone(),
                voice: job.spot.voice.clone(),
            }),
            _ => None,
        };
        TaskRun {
            principal,
            audience: job.audience,
            origin,
            prompt,
        }
    }
}

async fn run_task(
    tasks: Option<Arc<dyn TaskPort>>,
    run: TaskRun,
    locale: sintra_shared::Locale,
) -> String {
    let failed = || {
        pick(
            locale,
            "The scheduled task failed.",
            "Запланированная задача не выполнилась.",
        )
        .to_owned()
    };
    let Some(tasks) = tasks else {
        return failed();
    };
    match tasks.run(run).await {
        Ok(answer) if !answer.trim().is_empty() => answer,
        Ok(_) => failed(),
        Err(error) => {
            tracing::warn!(error = %error.message(), "a scheduled task failed");
            failed()
        }
    }
}
