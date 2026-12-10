//! A scheduled job: what it does, when, for whom and where it reports.

use crate::domain::schedule::Schedule;
use crate::domain::target::{DeliverTo, Spot};
use crate::domain::zone::Zone;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use sintra_identity::{Directory, Principal, Role};
use sintra_shared::{Locale, PrincipalId};
use std::fmt;

/// A job's number, short enough to say or type ("cancel 12").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct JobId(pub i64);

impl fmt::Display for JobId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// What a job does when it runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JobKind {
    /// A countdown, optionally named ("pasta").
    Timer {
        /// The name, if one was given.
        name: Option<String>,
        /// The countdown length.
        seconds: u64,
    },
    /// A time-of-day alarm.
    Alarm {
        /// What it is for, if said.
        label: Option<String>,
    },
    /// A reminder with its text.
    Reminder {
        /// What to remind of.
        text: String,
    },
    /// An agent turn run as the owner; its answer is delivered.
    Task {
        /// The request the agent answers.
        prompt: String,
    },
}

impl JobKind {
    /// The kind's name: `timer`, `alarm`, `reminder` or `task`.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Timer { .. } => "timer",
            Self::Alarm { .. } => "alarm",
            Self::Reminder { .. } => "reminder",
            Self::Task { .. } => "task",
        }
    }
}

/// Where a job is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    /// Waiting for its next run.
    Active,
    /// Ran its last time.
    Done,
    /// Due while Sintra was down for longer than the grace period.
    Missed,
    /// Cancelled by a person.
    Cancelled,
}

/// Who a job runs as, saved with it: a person's roles are read again from
/// `acl.toml` when it runs, so a revoked grant takes effect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Owner {
    /// The principal id.
    pub id: PrincipalId,
    /// Roles when the job was made.
    pub roles: Vec<String>,
}

impl Owner {
    /// The principal as saved, speaking `locale`.
    pub fn principal(&self, locale: Locale) -> Principal {
        Principal {
            id: self.id.clone(),
            roles: self.roles.iter().cloned().map(Role::new).collect(),
            locale,
        }
    }
}

impl Owner {
    /// The principal a run acts as: roles read again from `acl.toml` when
    /// the person is listed there, so a revoked grant takes effect.
    pub fn current(&self, directory: &Directory, locale: Locale) -> Principal {
        let mut principal = self.principal(locale);
        if let Some(person) = directory.person(&self.id) {
            principal.roles = person.roles.clone();
        }
        principal
    }
}

impl From<&Principal> for Owner {
    fn from(principal: &Principal) -> Self {
        Self {
            id: principal.id.clone(),
            roles: principal
                .roles
                .iter()
                .map(|r| r.as_str().to_owned())
                .collect(),
        }
    }
}

/// One job.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    /// Assigned by the store; 0 before it is saved.
    pub id: JobId,
    /// Who made it.
    pub owner: Owner,
    /// Who it is for; usually the owner.
    pub recipient: PrincipalId,
    /// What it does.
    pub kind: JobKind,
    /// When it runs.
    pub schedule: Schedule,
    /// The zone its wall-clock times are read in.
    pub zone: Zone,
    /// Where it was asked.
    pub spot: Spot,
    /// Where it reports.
    pub deliver_to: DeliverTo,
    /// The language of its messages.
    pub locale: Locale,
    /// People who heard the request, the audience of an agent task's turn.
    pub audience: usize,
    /// When it was made.
    pub created_at: Timestamp,
    /// The next run; `None` once it is finished.
    pub next_run: Option<Timestamp>,
    /// The last run, if any.
    pub last_run: Option<Timestamp>,
    /// Where it is in its life.
    pub state: JobState,
}

impl Job {
    /// Whether it still waits for a run.
    pub fn is_active(&self) -> bool {
        self.state == JobState::Active
    }

    /// Whether `principal` may see and cancel it: its owner or recipient.
    pub fn belongs_to(&self, principal: &PrincipalId) -> bool {
        &self.owner.id == principal || &self.recipient == principal
    }

    /// Moves to the run after `after`, or finishes the job.
    pub fn advance(&mut self, after: Timestamp) {
        self.next_run = self.schedule.next_after(after, &self.zone);
        if self.next_run.is_none() {
            self.state = JobState::Done;
        }
    }

    /// Ends the job in `state`.
    pub fn finish(&mut self, state: JobState) {
        self.state = state;
        self.next_run = None;
    }
}
