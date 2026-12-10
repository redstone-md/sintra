//! Tools that ship with Sintra.

mod schedule;
mod time;
mod voice;

use crate::application::registry::ToolRegistry;
use std::sync::Arc;

pub use schedule::register_schedule;
pub use time::TimeNow;
pub use voice::register_voice;

/// Registers every built-in tool.
pub fn register_builtin(registry: &mut ToolRegistry) {
    registry.register(Arc::new(TimeNow));
}
