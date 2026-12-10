//! What the dashboard and `/status` show about a server.

use serde::Serialize;

/// Connection state of one server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ServerState {
    /// Switched off in the configuration.
    Disabled,
    /// Deferred and not used yet.
    Idle,
    /// Starting or handshaking.
    Connecting,
    /// Session open, tools listed.
    Connected,
    /// The last attempt failed or the session dropped; retried with backoff.
    Error,
}

/// Status of one server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServerStatus {
    /// Server name.
    pub name: String,
    /// `stdio` or `http`.
    pub transport: &'static str,
    /// Connection state.
    pub state: ServerState,
    /// Tools stay out of the prompt until `tools.search` finds them.
    pub hidden: bool,
    /// Connects on first use.
    pub deferred: bool,
    /// Tools the server lists, switched on or not.
    pub tools: usize,
    /// Why the last attempt or call failed; never holds secret values.
    pub last_error: Option<String>,
    /// Seconds until the next connection attempt, while backing off.
    pub retry_in_secs: Option<u64>,
}

/// One tool a server lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolInfo {
    /// Registry name, `mcp.<server>.<tool>`.
    pub name: String,
    /// The server's own name for it, used in `[mcp.servers.tools.<tool>]`.
    pub original: String,
    /// Description from the server.
    pub description: String,
    /// Offered to the model.
    pub enabled: bool,
    /// ACL capability.
    pub capability: String,
    /// Risk level.
    pub risk: sintra_config::ToolRisk,
}
