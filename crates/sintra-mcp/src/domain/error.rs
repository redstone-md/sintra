//! Why an MCP server could not be used.

use std::time::Duration;

/// Errors of connecting to a server and calling its tools. Messages never
/// carry secret values: header and environment errors name the secret only.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum McpError {
    /// The server entry cannot be turned into a connection.
    #[error("{0}")]
    Config(String),
    /// Starting the process, the HTTP session or the MCP handshake failed.
    #[error("cannot connect: {0}")]
    Connect(String),
    /// The last attempt failed and the next one is not due yet.
    #[error("unavailable, next attempt in {}s: {last_error}", retry_in.as_secs())]
    Backoff {
        /// Time until the next attempt.
        retry_in: Duration,
        /// Why the last attempt failed.
        last_error: String,
    },
    /// The server is switched off or was removed.
    #[error("the server is disabled")]
    Disabled,
    /// The call did not finish in time.
    #[error("no answer within {}s", .0.as_secs())]
    Timeout(Duration),
    /// The server answered the call with a protocol or transport error.
    #[error("call failed: {0}")]
    Call(String),
}
