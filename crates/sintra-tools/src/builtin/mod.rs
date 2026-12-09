//! Tools that ship with Sintra.

mod time;

use crate::application::registry::ToolRegistry;
use std::sync::Arc;

pub use time::TimeNow;

/// Registers every built-in tool.
pub fn register_builtin(registry: &mut ToolRegistry) {
    registry.register(Arc::new(TimeNow));
}
