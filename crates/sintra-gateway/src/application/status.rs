//! Reports what is running.

use crate::domain::status::StatusDto;
use sintra_config::Profile;
use std::time::Instant;

/// Builds the status from fixed facts and the server start time.
#[derive(Debug, Clone)]
pub struct StatusService {
    version: &'static str,
    profile: Profile,
    started: Instant,
}

impl StatusService {
    /// Creates the service; `started` is when the server began accepting requests.
    pub fn new(version: &'static str, profile: Profile, started: Instant) -> Self {
        Self {
            version,
            profile,
            started,
        }
    }

    /// The current status.
    pub fn status(&self) -> StatusDto {
        StatusDto {
            name: "sintra",
            version: self.version,
            profile: self.profile,
            uptime_secs: self.started.elapsed().as_secs(),
        }
    }
}
