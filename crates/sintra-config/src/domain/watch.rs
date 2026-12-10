//! Watches: pages the agent polls to react on its own when they change.

use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// The `[watch]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct WatchConfig {
    /// Accept and check watches.
    pub enabled: bool,
    /// Shortest time between two checks of one watch, in seconds.
    pub min_interval_seconds: u64,
    /// Time between checks when the request names none, in seconds.
    pub default_interval_seconds: u64,
    /// Active watches one person may have.
    pub max_active: usize,
    /// Lifetime when the request names none, in minutes.
    pub default_ttl_minutes: u64,
    /// Longest lifetime, in minutes.
    pub max_ttl_minutes: u64,
    /// Failed checks in a row that stop a watch.
    pub max_failures: u32,
}

impl WatchConfig {
    /// Allowed `min_interval_seconds`.
    pub const MIN_INTERVAL: RangeInclusive<u64> = 2..=3_600;
    /// Allowed `max_active`.
    pub const MAX_ACTIVE: RangeInclusive<usize> = 1..=100;
    /// Allowed `max_ttl_minutes`: up to a week.
    pub const MAX_TTL: RangeInclusive<u64> = 1..=10_080;
    /// Allowed `max_failures`.
    pub const MAX_FAILURES: RangeInclusive<u32> = 1..=100;

    /// Checks the ranges and that the defaults fit the limits.
    pub fn validate(&self) -> Result<(), String> {
        let within = |name: &str, ok: bool, range: String| {
            if ok {
                Ok(())
            } else {
                Err(format!("watch.{name} must be {range}"))
            }
        };
        let range = |r: &RangeInclusive<u64>| format!("between {} and {}", r.start(), r.end());
        within(
            "min_interval_seconds",
            Self::MIN_INTERVAL.contains(&self.min_interval_seconds),
            range(&Self::MIN_INTERVAL),
        )?;
        within(
            "default_interval_seconds",
            (self.min_interval_seconds..=86_400).contains(&self.default_interval_seconds),
            "between min_interval_seconds and 86400".into(),
        )?;
        within(
            "max_active",
            Self::MAX_ACTIVE.contains(&self.max_active),
            "between 1 and 100".into(),
        )?;
        within(
            "max_ttl_minutes",
            Self::MAX_TTL.contains(&self.max_ttl_minutes),
            range(&Self::MAX_TTL),
        )?;
        within(
            "default_ttl_minutes",
            (1..=self.max_ttl_minutes).contains(&self.default_ttl_minutes),
            "between 1 and max_ttl_minutes".into(),
        )?;
        within(
            "max_failures",
            Self::MAX_FAILURES.contains(&self.max_failures),
            "between 1 and 100".into(),
        )
    }
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            min_interval_seconds: 10,
            default_interval_seconds: 30,
            max_active: 5,
            default_ttl_minutes: 120,
            max_ttl_minutes: 720,
            max_failures: 5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::WatchConfig;

    #[test]
    fn defaults_must_fit_the_limits() {
        assert_eq!(WatchConfig::default().validate(), Ok(()));
        let long_default = WatchConfig {
            default_ttl_minutes: 800,
            ..WatchConfig::default()
        };
        assert!(long_default.validate().is_err());
    }
}
