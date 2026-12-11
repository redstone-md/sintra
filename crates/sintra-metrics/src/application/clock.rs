//! Wall-clock time for series slots and live events.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Unix seconds now.
pub fn now_secs() -> u64 {
    since_epoch(SystemTime::now()).as_secs()
}

/// Unix milliseconds now.
pub fn now_ms() -> u64 {
    millis(since_epoch(SystemTime::now()))
}

/// Unix milliseconds of a monotonic instant, taken from the wall clock now.
pub fn wall_ms(at: Instant) -> u64 {
    let now = Instant::now();
    let wall = since_epoch(SystemTime::now());
    let back = now.saturating_duration_since(at);
    millis(wall.saturating_sub(back))
}

/// Whole milliseconds of a duration.
pub fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

fn since_epoch(time: SystemTime) -> Duration {
    time.duration_since(UNIX_EPOCH).unwrap_or_default()
}
