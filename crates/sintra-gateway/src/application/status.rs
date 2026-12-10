//! Reports what is running.

use crate::domain::status::StatusDto;
use sintra_config::ConfigStore;
use sintra_host::ChannelStatusBoard;
use sintra_mcp::McpManager;
use std::sync::Arc;
use std::time::Instant;

/// Builds the status from the version, the live configuration, the start
/// time and the channel supervisor's board.
#[derive(Clone)]
pub struct StatusService {
    version: &'static str,
    store: Arc<ConfigStore>,
    started: Instant,
    channels: Arc<ChannelStatusBoard>,
    mcp: Option<Arc<McpManager>>,
}

impl StatusService {
    /// Creates the service; `started` is when the server began accepting requests.
    pub fn new(
        version: &'static str,
        store: Arc<ConfigStore>,
        started: Instant,
        channels: Arc<ChannelStatusBoard>,
    ) -> Self {
        Self {
            version,
            store,
            started,
            channels,
            mcp: None,
        }
    }

    /// Adds the MCP servers to the status.
    pub fn with_mcp(mut self, manager: Arc<McpManager>) -> Self {
        self.mcp = Some(manager);
        self
    }

    /// The current status.
    pub fn status(&self) -> StatusDto {
        StatusDto {
            name: "sintra",
            version: self.version,
            profile: self.store.get().profile,
            uptime_secs: self.started.elapsed().as_secs(),
            channels: self.channels.snapshot(),
            mcp: self.mcp.as_ref().map(|m| m.status()).unwrap_or_default(),
        }
    }
}
