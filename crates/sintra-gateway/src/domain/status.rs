//! The `/status` response.

use serde::Serialize;
use sintra_config::Profile;
use sintra_host::ChannelStatus;
use sintra_mcp::ServerStatus;

/// What is running and for how long.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusDto {
    /// Always `sintra`.
    pub name: &'static str,
    /// Version of the running binary.
    pub version: &'static str,
    /// Hardware profile from the configuration.
    pub profile: Profile,
    /// Seconds since the server started.
    pub uptime_secs: u64,
    /// Chat channels and their adapter state.
    pub channels: Vec<ChannelStatus>,
    /// MCP servers: state, tool count and last error.
    pub mcp: Vec<ServerStatus>,
}
