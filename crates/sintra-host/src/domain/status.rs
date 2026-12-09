//! The state of one channel, as `/api/v1/status` reports it.

use serde::Serialize;

/// Where a channel adapter is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelState {
    /// Switched off in `[channels]`.
    Disabled,
    /// Switched on, but its bot token is not set.
    MissingToken,
    /// Connecting.
    Starting,
    /// Receiving messages.
    Connected,
    /// Failed to start or lost the connection; `detail` says why.
    Error,
}

/// One channel's status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChannelStatus {
    /// Channel id, such as `telegram`.
    pub id: &'static str,
    /// Whether `[channels.<id>] enabled` is true.
    pub enabled: bool,
    /// Current state.
    pub state: ChannelState,
    /// Why it is in the error state; never contains a token.
    pub detail: Option<String>,
}
