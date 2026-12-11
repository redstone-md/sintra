//! Tools domain.
//!
//! Built-in tools, MCP server tools (`mcp.<server>.<tool>`) and skill scripts all
//! implement [`Tool`] and live in one [`ToolRegistry`]. The registry shows the model
//! only the tools the principal may use.

pub mod application;
pub mod builtin;
pub mod domain;

pub use application::registry::ToolRegistry;
pub use builtin::{
    Everyday, PageReader, PublicAddressGuard, guarded_downloader, register_browser,
    register_builtin, register_everyday, register_lichess, register_memory, register_recording,
    register_schedule, register_sound, register_voice, register_watch,
};
pub use domain::source::ToolSource;
pub use domain::tool::{Risk, Tool, ToolContext, ToolOutput};
