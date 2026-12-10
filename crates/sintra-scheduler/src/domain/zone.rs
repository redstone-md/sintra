//! The IANA time zone a job's wall-clock times are read in.

use crate::domain::error::ScheduleError;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use std::fmt;

/// A validated IANA zone name, such as `Europe/Moscow`. Stored by name so a
/// tzdata update applies to saved jobs.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Zone(String);

impl Zone {
    /// Coordinated Universal Time.
    pub fn utc() -> Self {
        Self("UTC".into())
    }

    /// Checks `name` against the time zone database.
    pub fn parse(name: &str) -> Result<Self, ScheduleError> {
        let name = name.trim();
        TimeZone::get(name)
            .map(|_| Self(name.to_owned()))
            .map_err(|_| ScheduleError::Invalid(format!("unknown time zone {name:?}")))
    }

    /// The host's zone, or UTC when the host names none.
    pub fn system() -> Self {
        TimeZone::system()
            .iana_name()
            .and_then(|name| Self::parse(name).ok())
            .unwrap_or_else(Self::utc)
    }

    /// The zone name.
    pub fn name(&self) -> &str {
        &self.0
    }

    /// The zone's rules. A name that left the database since it was saved
    /// falls back to UTC rather than stopping the job.
    pub fn tz(&self) -> TimeZone {
        TimeZone::get(&self.0).unwrap_or(TimeZone::UTC)
    }
}

impl TryFrom<String> for Zone {
    type Error = ScheduleError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        Self::parse(&name)
    }
}

impl From<Zone> for String {
    fn from(zone: Zone) -> Self {
        zone.0
    }
}

impl fmt::Display for Zone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
