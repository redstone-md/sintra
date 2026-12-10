//! The `/schedule` responses.

use serde::Serialize;
use sintra_scheduler::{DeliverTo, Job, JobKind, JobState};

/// The scheduler as the dashboard sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScheduleDto {
    /// Whether `[scheduler] enabled` is on.
    pub enabled: bool,
    /// Every job, active ones first.
    pub jobs: Vec<JobDto>,
}

/// One job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobDto {
    /// The job number.
    pub id: i64,
    /// `timer`, `alarm`, `reminder` or `task`.
    pub kind: &'static str,
    /// The reminder text, task prompt, timer name or alarm label.
    pub detail: Option<String>,
    /// Who made it.
    pub owner: String,
    /// Who it is for.
    pub recipient: String,
    /// Where it is in its life.
    pub state: JobState,
    /// The next run, RFC 3339 with the zone in brackets.
    pub next_run: Option<String>,
    /// The last run.
    pub last_run: Option<String>,
    /// When it was made.
    pub created_at: String,
    /// The zone of its times.
    pub zone: String,
    /// Whether it repeats.
    pub repeats: bool,
    /// The cron pattern or interval in seconds of a repeating job.
    pub repeat: Option<String>,
    /// Where it reports.
    pub deliver_to: DeliverTo,
}

impl From<&Job> for JobDto {
    fn from(job: &Job) -> Self {
        let tz = job.zone.tz();
        let time = |t: jiff::Timestamp| t.to_zoned_datetime(tz.clone()).to_string();
        let detail = match &job.kind {
            JobKind::Timer { name, .. } => name.clone(),
            JobKind::Alarm { label } => label.clone(),
            JobKind::Reminder { text } => Some(text.clone()),
            JobKind::Task { prompt } => Some(prompt.clone()),
        };
        let repeat = match &job.schedule {
            sintra_scheduler::Schedule::Once { .. } => None,
            sintra_scheduler::Schedule::Every { seconds, .. } => Some(format!("every {seconds}s")),
            sintra_scheduler::Schedule::Cron { pattern } => Some(pattern.clone()),
        };
        Self {
            id: job.id.0,
            kind: job.kind.name(),
            detail,
            owner: job.owner.id.to_string(),
            recipient: job.recipient.to_string(),
            state: job.state,
            next_run: job.next_run.map(time),
            last_run: job.last_run.map(time),
            created_at: time(job.created_at),
            zone: job.zone.to_string(),
            repeats: job.schedule.repeats(),
            repeat,
            deliver_to: job.deliver_to,
        }
    }
}
