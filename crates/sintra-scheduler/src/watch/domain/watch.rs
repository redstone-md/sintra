//! A watch: what it reads, how often, for whom, where it speaks and how long.

use crate::domain::job::Owner;
use crate::domain::target::Spot;
use crate::watch::domain::source::Source;
use crate::watch::domain::value::Observed;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use sintra_shared::{Locale, PrincipalId};
use std::fmt;

/// A watch's number, short enough to say ("stop watch 3").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WatchId(pub i64);

impl fmt::Display for WatchId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Where a watch is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WatchState {
    /// Checking at its interval.
    Active,
    /// Its lifetime ended.
    Expired,
    /// Stopped after too many failed checks in a row.
    Failed,
    /// Cancelled by a person.
    Cancelled,
}

/// What a check found, for the runner to act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The first value, or the same as before.
    Unchanged,
    /// The value changed from `before`.
    Changed {
        /// What the previous check saw.
        before: Option<Observed>,
    },
    /// The check failed and the watch goes on.
    Failed,
    /// The check failed once too often; the watch stopped.
    Stopped,
}

/// One watch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Watch {
    /// Assigned by the store; 0 before it is saved.
    pub id: WatchId,
    /// Who made it; its turns run as this person.
    pub owner: Owner,
    /// A short name for people, such as "chess board".
    pub label: String,
    /// What it reads.
    pub source: Source,
    /// What the agent should do when the value changes, in the creator's words.
    pub instruction: String,
    /// Where it was asked; its turns run in that conversation.
    pub spot: Spot,
    /// The language of the person who asked.
    pub locale: Locale,
    /// People who heard the request, the audience of its turns.
    pub audience: usize,
    /// Seconds between checks.
    pub interval_seconds: u64,
    /// When it was made.
    pub created_at: Timestamp,
    /// When it ends on its own.
    pub expires_at: Timestamp,
    /// The next check; `None` once it ended.
    pub next_check: Option<Timestamp>,
    /// The last check, if any.
    pub last_check: Option<Timestamp>,
    /// The last change seen, if any.
    pub last_change: Option<Timestamp>,
    /// What the last successful check saw.
    pub value: Option<Observed>,
    /// Changes reported so far.
    pub changes: u32,
    /// Failed checks in a row.
    pub failures: u32,
    /// Why the last check failed, if it did.
    pub last_error: Option<String>,
    /// Where it is in its life.
    pub state: WatchState,
}

impl Watch {
    /// Whether it still checks.
    pub fn is_active(&self) -> bool {
        self.state == WatchState::Active
    }

    /// Whether `person` made it and so may see and cancel it.
    pub fn belongs_to(&self, person: &PrincipalId) -> bool {
        &self.owner.id == person
    }

    /// Whether its lifetime is over at `now`.
    pub fn expired(&self, now: Timestamp) -> bool {
        self.expires_at <= now
    }

    /// Ends the watch in `state`.
    pub fn finish(&mut self, state: WatchState) {
        self.state = state;
        self.next_check = None;
    }

    /// Records a successful check at `now` that saw `seen`.
    pub fn observe(&mut self, seen: Observed, now: Timestamp) -> Outcome {
        self.checked(now);
        self.failures = 0;
        self.last_error = None;
        let before = self.value.replace(seen.clone());
        match before {
            Some(old) if !old.differs(&seen) => Outcome::Unchanged,
            None => Outcome::Unchanged,
            before => {
                self.changes += 1;
                self.last_change = Some(now);
                Outcome::Changed { before }
            }
        }
    }

    /// Records a failed check at `now`; after `max_failures` in a row the
    /// watch stops.
    pub fn fail(&mut self, error: String, now: Timestamp, max_failures: u32) -> Outcome {
        self.checked(now);
        self.failures += 1;
        self.last_error = Some(error);
        if self.failures >= max_failures {
            self.finish(WatchState::Failed);
            Outcome::Stopped
        } else {
            Outcome::Failed
        }
    }

    fn checked(&mut self, now: Timestamp) {
        self.last_check = Some(now);
        let step =
            SignedDuration::from_secs(i64::try_from(self.interval_seconds).unwrap_or(i64::MAX));
        self.next_check = Some((now + step).min(self.expires_at));
    }
}
