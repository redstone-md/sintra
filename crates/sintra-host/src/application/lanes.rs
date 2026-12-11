//! A queue per conversation: its turns run one at a time in arrival order, and
//! only a few may wait, so a flood of messages cannot pile up unbounded work.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Turns that may wait behind the running one in a conversation.
pub(crate) const MAX_WAITING: usize = 3;

/// What happened to a job offered to a lane.
pub(crate) enum Admission<T> {
    /// The lane was idle: the caller runs the job, then asks [`ConversationLanes::next`].
    Run(T),
    /// The job waits behind the running one.
    Queued,
    /// The lane is full and the job is dropped; `first` is set for the first
    /// dropped job since the lane started, so the sender is told only once.
    Full {
        /// The dropped job.
        job: T,
        /// Whether this is the lane's first dropped job.
        first: bool,
    },
}

struct Lane<T> {
    waiting: VecDeque<T>,
    told_busy: bool,
}

/// Lanes by conversation key; a lane exists while one of its turns runs.
pub(crate) struct ConversationLanes<T> {
    lanes: Mutex<HashMap<String, Lane<T>>>,
}

impl<T> Default for ConversationLanes<T> {
    fn default() -> Self {
        Self {
            lanes: Mutex::new(HashMap::new()),
        }
    }
}

impl<T> ConversationLanes<T> {
    /// Offers `job` to the lane of `key`. Called in arrival order, it fixes
    /// the order the turns run in.
    pub(crate) fn admit(&self, key: &str, job: T) -> Admission<T> {
        let mut lanes = self.lock();
        let Some(lane) = lanes.get_mut(key) else {
            let idle = Lane {
                waiting: VecDeque::new(),
                told_busy: false,
            };
            lanes.insert(key.to_owned(), idle);
            return Admission::Run(job);
        };
        if lane.waiting.len() < MAX_WAITING {
            lane.waiting.push_back(job);
            waiting(1.0);
            return Admission::Queued;
        }
        let first = !std::mem::replace(&mut lane.told_busy, true);
        Admission::Full { job, first }
    }

    /// Offers `job` to the last job waiting in the lane of `key`; `fold`
    /// merges the two or hands `job` back. Returns the job when nothing
    /// waits or `fold` declined, for [`admit`](Self::admit).
    pub(crate) fn fold(
        &self,
        key: &str,
        job: T,
        fold: impl FnOnce(&mut T, T) -> Option<T>,
    ) -> Option<T> {
        let mut lanes = self.lock();
        match lanes.get_mut(key).and_then(|lane| lane.waiting.back_mut()) {
            Some(last) => fold(last, job),
            None => Some(job),
        }
    }

    /// The next waiting job of `key`, or `None` after closing the idle lane.
    pub(crate) fn next(&self, key: &str) -> Option<T> {
        let mut lanes = self.lock();
        let job = lanes.get_mut(key)?.waiting.pop_front();
        match job {
            Some(_) => waiting(-1.0),
            None => drop(lanes.remove(key)),
        }
        job
    }

    /// Drops the jobs waiting in the lane of `key` and returns how many there
    /// were; the running one is left to its runner.
    pub(crate) fn clear_waiting(&self, key: &str) -> usize {
        let dropped = self
            .lock()
            .get_mut(key)
            .map_or(0, |lane| std::mem::take(&mut lane.waiting).len());
        waiting(-(dropped as f64));
        dropped
    }

    /// Drops the lane of `key` with its waiting jobs, after its runner died.
    pub(crate) fn abandon(&self, key: &str) {
        if let Some(lane) = self.lock().remove(key) {
            waiting(-(lane.waiting.len() as f64));
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Lane<T>>> {
        self.lanes.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Moves the gauge of turns waiting behind a running one, across lanes.
fn waiting(delta: f64) {
    metrics::gauge!("host.turns_waiting").increment(delta);
}
