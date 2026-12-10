//! Timers, alarms, reminders and scheduled agent tasks.

use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// The `[scheduler]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct SchedulerConfig {
    /// Accept and run jobs.
    pub enabled: bool,
    /// How late, in seconds, a job may still run after a restart; a later
    /// one-shot job is reported as missed instead.
    pub grace_seconds: u64,
    /// Active jobs one person may own.
    pub max_jobs_per_person: usize,
    /// IANA zone for people whose `acl.toml` entry names none; `None` uses
    /// the host's zone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

impl SchedulerConfig {
    /// Allowed `grace_seconds`.
    pub const GRACE_SECONDS: RangeInclusive<u64> = 0..=86_400;
    /// Allowed `max_jobs_per_person`.
    pub const MAX_JOBS: RangeInclusive<usize> = 1..=1_000;

    /// Checks the ranges and the zone name.
    pub fn validate(&self) -> Result<(), String> {
        if !Self::GRACE_SECONDS.contains(&self.grace_seconds) {
            return Err(format!(
                "scheduler.grace_seconds must be at most {}",
                Self::GRACE_SECONDS.end()
            ));
        }
        if !Self::MAX_JOBS.contains(&self.max_jobs_per_person) {
            return Err(format!(
                "scheduler.max_jobs_per_person must be between {} and {}",
                Self::MAX_JOBS.start(),
                Self::MAX_JOBS.end()
            ));
        }
        if let Some(zone) = &self.timezone
            && jiff::tz::TimeZone::get(zone.trim()).is_err()
        {
            return Err(format!(
                "scheduler.timezone {zone:?} is not an IANA time zone"
            ));
        }
        Ok(())
    }
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            grace_seconds: 300,
            max_jobs_per_person: 50,
            timezone: None,
        }
    }
}
