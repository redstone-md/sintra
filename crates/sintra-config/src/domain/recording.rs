//! Voice-room recordings: where they go, how long they may run and how
//! much is kept.

use crate::domain::data_dir::data_path;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

/// The `[recording]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct RecordingConfig {
    /// Allow recordings at all.
    pub enabled: bool,
    /// Recordings folder, relative to the configuration; unset uses
    /// `sintra/recordings` in the user's data directory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dir: Option<PathBuf>,
    /// A recording stops by itself after this many minutes.
    pub max_minutes: u32,
    /// Finished recordings are deleted after this many days; 0 keeps them.
    pub keep_days: u32,
    /// The folder may hold this many megabytes; the oldest recordings go
    /// first and a running one stops when it alone is over.
    pub max_total_mb: u64,
    /// Anyone in the room may stop a recording, whatever `acl.toml` says
    /// about `recording.stop`.
    pub anyone_can_stop: bool,
    /// Show 🔴 before Sintra's nickname in a guild while it records.
    pub nickname_indicator: bool,
}

impl RecordingConfig {
    /// Allowed [`Self::max_minutes`]: up to 12 hours.
    pub const MAX_MINUTES: RangeInclusive<u32> = 1..=720;
    /// Allowed [`Self::keep_days`]: up to 10 years.
    pub const KEEP_DAYS: RangeInclusive<u32> = 0..=3650;
    /// Allowed [`Self::max_total_mb`]: 16 MB to 1 TB.
    pub const TOTAL_MB: RangeInclusive<u64> = 16..=1_048_576;

    /// The recordings folder: [`Self::dir`] beside `config_path`, else
    /// `sintra/recordings` in the user's data directory.
    pub fn path(&self, config_path: &Path) -> PathBuf {
        data_path(config_path, self.dir.as_deref(), "recordings")
    }

    /// Checks the ranges.
    pub fn validate(&self) -> Result<(), String> {
        let out = |key: &str, range: String| Err(format!("recording.{key} must be {range}"));
        if !Self::MAX_MINUTES.contains(&self.max_minutes) {
            return out("max_minutes", range(&Self::MAX_MINUTES));
        }
        if !Self::KEEP_DAYS.contains(&self.keep_days) {
            return out("keep_days", range(&Self::KEEP_DAYS));
        }
        if !Self::TOTAL_MB.contains(&self.max_total_mb) {
            return out("max_total_mb", range(&Self::TOTAL_MB));
        }
        Ok(())
    }
}

fn range<T: std::fmt::Display>(range: &RangeInclusive<T>) -> String {
    format!("{} to {}", range.start(), range.end())
}

impl Default for RecordingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            dir: None,
            max_minutes: 120,
            keep_days: 30,
            max_total_mb: 2048,
            anyone_can_stop: true,
            nickname_indicator: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RecordingConfig;

    #[test]
    fn limits_outside_their_ranges_are_rejected() {
        let config = |text: &str| toml::from_str::<RecordingConfig>(text).unwrap().validate();
        assert!(config("").is_ok());
        assert!(config("max_minutes = 0").is_err());
        assert!(config("keep_days = 0").is_ok());
        assert!(config("max_total_mb = 1").is_err());
    }
}
