//! How long a recording may run and how much the recordings may keep.

use std::time::Duration;

/// Limits from `[recording]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordingLimits {
    /// A recording stops by itself after this long.
    pub max_duration: Duration,
    /// Finished recordings older than this are deleted; `None` keeps them.
    pub keep_for: Option<Duration>,
    /// The recordings folder may hold this many bytes; the oldest finished
    /// recordings go first, and a running one stops when it alone is over.
    pub max_total_bytes: u64,
}

impl Default for RecordingLimits {
    fn default() -> Self {
        Self {
            max_duration: Duration::from_secs(120 * 60),
            keep_for: Some(Duration::from_secs(30 * 86_400)),
            max_total_bytes: 2048 * 1024 * 1024,
        }
    }
}
