//! Lichess's rate limits: one request at a time, and a pause after a 429
//! for as long as `Retry-After` says, a minute when it says nothing.

use reqwest::header::{HeaderMap, RETRY_AFTER};
use std::sync::Mutex;
use std::time::Duration;
use tokio::time::Instant;

/// Pause after a 429 without `Retry-After`, as the API docs ask.
pub const DEFAULT_PAUSE: Duration = Duration::from_secs(60);
/// Longest pause taken from a header.
const MAX_PAUSE: Duration = Duration::from_secs(15 * 60);

/// When requests may go out again.
#[derive(Debug, Default)]
pub struct RateGate {
    until: Mutex<Option<Instant>>,
}

impl RateGate {
    /// The time left before requests may go out, if any.
    pub fn remaining(&self) -> Option<Duration> {
        let until = (*self.until.lock().unwrap_or_else(|e| e.into_inner()))?;
        until
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
    }

    /// Holds requests back after a 429 with `headers`; returns the pause.
    pub fn limited(&self, headers: &HeaderMap) -> Duration {
        let pause = headers
            .get(RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map_or(DEFAULT_PAUSE, Duration::from_secs)
            .min(MAX_PAUSE);
        *self.until.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now() + pause);
        tracing::warn!(
            seconds = pause.as_secs(),
            "Lichess rate limit reached; pausing"
        );
        pause
    }
}
