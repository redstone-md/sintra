//! The `[watch]` settings the service applies.

use std::time::Duration;

/// Limits of watches.
#[derive(Debug, Clone)]
pub struct WatchSettings {
    /// When false every request is refused and nothing is checked.
    pub enabled: bool,
    /// Shortest interval between checks; a shorter one is raised to it.
    pub min_interval: Duration,
    /// Interval when the request names none.
    pub default_interval: Duration,
    /// Active watches one person may have.
    pub max_active: usize,
    /// Lifetime when the request names none.
    pub default_ttl: Duration,
    /// Longest lifetime; a longer one is cut to it.
    pub max_ttl: Duration,
    /// Failed checks in a row that stop a watch.
    pub max_failures: u32,
}

impl Default for WatchSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            min_interval: Duration::from_secs(10),
            default_interval: Duration::from_secs(30),
            max_active: 5,
            default_ttl: Duration::from_secs(2 * 3600),
            max_ttl: Duration::from_secs(12 * 3600),
            max_failures: 5,
        }
    }
}
