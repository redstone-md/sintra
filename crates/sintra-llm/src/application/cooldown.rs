//! Remembers which provider and model failed recently, so the chain stops
//! knocking on a door that just said no.

use crate::domain::error::ProviderError;
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tokio::time::Instant;

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(3600);

/// Rate limits and outages usually clear within minutes.
const TRANSIENT: [Duration; 4] = [
    MINUTE,
    Duration::from_secs(300),
    Duration::from_secs(1500),
    HOUR,
];
/// A bad key or retired model needs a person; checking hourly is plenty.
const MISCONFIGURED: [Duration; 4] = [
    Duration::from_secs(300),
    Duration::from_secs(1500),
    HOUR,
    Duration::from_secs(5 * 3600),
];
/// An empty balance rarely refills the same day.
const BILLING: [Duration; 2] = [
    Duration::from_secs(5 * 3600),
    Duration::from_secs(24 * 3600),
];

#[derive(Debug, Clone, Copy)]
struct Entry {
    failures: usize,
    until: Instant,
}

/// Cooldowns keyed by provider and model. Each failure in a row moves one
/// step along its class's schedule (rate limit 1 m, 5 m, 25 m, 1 h; billing
/// 5 h, 24 h); a success forgets the entry. Shared by every chain a
/// [`LiveChain`](crate::LiveChain) builds, so a saved configuration keeps it.
#[derive(Debug, Default)]
pub struct Cooldowns {
    entries: Mutex<HashMap<String, Entry>>,
}

impl Cooldowns {
    /// An empty map.
    pub fn new() -> Self {
        Self::default()
    }

    /// The map key of a provider's model.
    pub fn key(provider: &str, model: &str) -> String {
        format!("{provider}/{model}")
    }

    /// Time left before `key` may be tried again, or `None` when it may now.
    pub fn remaining(&self, key: &str) -> Option<Duration> {
        let now = Instant::now();
        self.lock()
            .get(key)
            .and_then(|entry| entry.until.checked_duration_since(now))
            .filter(|left| !left.is_zero())
    }

    /// Records a failure and returns the cooldown it started; errors about
    /// the request itself start none.
    pub fn fail(&self, key: &str, error: &ProviderError) -> Option<Duration> {
        let schedule: &[Duration] = match error {
            ProviderError::RateLimited | ProviderError::Unavailable(_) => &TRANSIENT,
            ProviderError::Misconfigured(_) => &MISCONFIGURED,
            ProviderError::Billing(_) => &BILLING,
            ProviderError::ContextOverflow(_) | ProviderError::Rejected(_) => return None,
        };
        let mut entries = self.lock();
        let failures = entries.get(key).map_or(0, |e| e.failures) + 1;
        let wait = schedule[failures.min(schedule.len()) - 1];
        entries.insert(
            key.to_owned(),
            Entry {
                failures,
                until: Instant::now() + wait,
            },
        );
        Some(wait)
    }

    /// Forgets `key` after it answered.
    pub fn succeed(&self, key: &str) {
        self.lock().remove(key);
    }

    /// Forgets every entry, for example after a key was saved.
    pub fn clear(&self) {
        self.lock().clear();
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Entry>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
