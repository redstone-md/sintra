//! A port for tools that come and go at runtime, such as MCP server tools.

use crate::domain::tool::{Tool, ToolContext};
use std::sync::Arc;

/// A dynamic set of tools the registry asks on every turn. Static tools are
/// registered once; a source answers from its current state, so servers that
/// connect, drop or change their tool list need no re-registration.
pub trait ToolSource: Send + Sync {
    /// Tools to offer the model for `ctx` now. Hidden tools are left out
    /// until something promotes them.
    fn offered(&self, ctx: &ToolContext) -> Vec<Arc<dyn Tool>>;

    /// A tool by name, offered or not.
    fn find(&self, name: &str) -> Option<Arc<dyn Tool>>;

    /// Called once at the start of every agent turn of `ctx`, before
    /// [`offered`](Self::offered); turn-counted state such as promotions
    /// ages here.
    fn begin_turn(&self, _ctx: &ToolContext) {}
}
