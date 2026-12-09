//! Reports what is running.

use crate::domain::status::StatusDto;
use sintra_config::ConfigStore;
use std::sync::Arc;
use std::time::Instant;

/// Builds the status from the version, the live configuration and the start time.
#[derive(Debug, Clone)]
pub struct StatusService {
    version: &'static str,
    store: Arc<ConfigStore>,
    started: Instant,
}

impl StatusService {
    /// Creates the service; `started` is when the server began accepting requests.
    pub fn new(version: &'static str, store: Arc<ConfigStore>, started: Instant) -> Self {
        Self {
            version,
            store,
            started,
        }
    }

    /// The current status.
    pub fn status(&self) -> StatusDto {
        StatusDto {
            name: "sintra",
            version: self.version,
            profile: self.store.get().profile,
            uptime_secs: self.started.elapsed().as_secs(),
        }
    }
}
