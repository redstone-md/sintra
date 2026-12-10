//! When a job runs: once, every fixed interval, or on a cron pattern read in
//! the job's time zone.

use crate::domain::error::ScheduleError;
use crate::domain::zone::Zone;
use croner::Cron;
use jiff::civil::{Time, Weekday};
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// A job's timing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Schedule {
    /// One run at an instant.
    Once {
        /// When.
        at: Timestamp,
    },
    /// Runs `seconds` apart, starting at `from`. Fixed intervals ignore the
    /// zone: "every 2 hours" stays 2 hours across a DST change.
    Every {
        /// The interval, at least [`Schedule::MIN_INTERVAL_SECONDS`].
        seconds: u64,
        /// The first run.
        from: Timestamp,
    },
    /// A five-field cron pattern (minute hour day month weekday), read in the
    /// job's zone: "0 8 * * *" is 08:00 local time on both sides of a DST
    /// change. A local time skipped by DST runs at the end of the gap; a
    /// repeated one runs once.
    Cron {
        /// The pattern.
        pattern: String,
    },
}

impl Schedule {
    /// Shortest interval of a repeating job.
    pub const MIN_INTERVAL_SECONDS: u64 = 60;

    /// A validated cron pattern.
    pub fn cron(pattern: &str) -> Result<Self, ScheduleError> {
        let pattern = pattern.trim();
        parse_cron(pattern)?;
        Ok(Self::Cron {
            pattern: pattern.to_owned(),
        })
    }

    /// A repeating interval starting at `from`.
    pub fn every(seconds: u64, from: Timestamp) -> Result<Self, ScheduleError> {
        if seconds < Self::MIN_INTERVAL_SECONDS {
            return Err(ScheduleError::Invalid(format!(
                "a repeating job needs an interval of at least {} seconds",
                Self::MIN_INTERVAL_SECONDS
            )));
        }
        Ok(Self::Every { seconds, from })
    }

    /// `time` every day, or only on `days` when some are given.
    pub fn at_time(time: Time, days: &[Weekday]) -> Self {
        let mut numbers: Vec<i8> = days.iter().map(|d| d.to_sunday_zero_offset()).collect();
        numbers.sort_unstable();
        numbers.dedup();
        let days = if numbers.is_empty() || numbers.len() == 7 {
            "*".to_owned()
        } else {
            numbers
                .iter()
                .map(i8::to_string)
                .collect::<Vec<_>>()
                .join(",")
        };
        Self::Cron {
            pattern: format!("{} {} * * {days}", time.minute(), time.hour()),
        }
    }

    /// Whether the job runs more than once.
    pub fn repeats(&self) -> bool {
        !matches!(self, Self::Once { .. })
    }

    /// The first run at or after `now`; `None` for a one-shot time that has
    /// passed or a pattern that never matches again.
    pub fn first(&self, now: Timestamp, zone: &Zone) -> Option<Timestamp> {
        match self {
            Self::Once { at } => (*at >= now).then_some(*at),
            Self::Every { from, .. } if *from >= now => Some(*from),
            _ => self.next_after(now - SignedDuration::from_secs(1), zone),
        }
    }

    /// The first run strictly after `after`.
    pub fn next_after(&self, after: Timestamp, zone: &Zone) -> Option<Timestamp> {
        match self {
            Self::Once { at } => (*at > after).then_some(*at),
            Self::Every { seconds, from } => {
                if after < *from {
                    return Some(*from);
                }
                let step = i64::try_from(*seconds).ok()?;
                let elapsed = (after - *from).as_secs();
                let runs = elapsed / step + 1;
                from.checked_add(SignedDuration::from_secs(runs.checked_mul(step)?))
                    .ok()
            }
            Self::Cron { pattern } => {
                let cron = parse_cron(pattern).ok()?;
                let start = after.to_zoned_datetime(zone.tz());
                cron.find_next_occurrence(&start, false)
                    .ok()
                    .map(|next| next.timestamp())
            }
        }
    }
}

fn parse_cron(pattern: &str) -> Result<Cron, ScheduleError> {
    if pattern.split_whitespace().count() != 5 {
        return Err(ScheduleError::Invalid(
            "a cron pattern has five fields: minute hour day month weekday".into(),
        ));
    }
    Cron::from_str(pattern)
        .map_err(|e| ScheduleError::Invalid(format!("invalid cron pattern {pattern:?}: {e}")))
}

#[cfg(test)]
#[path = "schedule_tests.rs"]
mod tests;
