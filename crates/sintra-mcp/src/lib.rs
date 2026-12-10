//! MCP client.
//!
//! Connects to the servers of `[[mcp.servers]]` (child processes over stdio
//! or streamable HTTP, through the `rmcp` SDK) and offers their tools to the
//! agent as `mcp.<server>.<tool>`, each behind an ACL capability and marked
//! untrusted. Servers marked `hidden` or `deferred` stay out of the prompt
//! until `tools.search` (SQLite FTS5, BM25) finds and promotes their tools.

pub mod application;
pub mod discovery;
pub mod domain;
pub mod infrastructure;

pub use application::manager::McpManager;
pub use application::probe::{ProbeReport, probe};
pub use domain::error::McpError;
pub use domain::naming::tool_name;
pub use domain::status::{ServerState, ServerStatus, ToolInfo};
