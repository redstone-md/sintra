//! Tools that ship with Sintra.

mod time;
mod voice;
mod voice_choice;

use crate::application::registry::ToolRegistry;
use std::sync::Arc;

pub use time::TimeNow;
pub use voice::register_voice;

/// Registers every built-in tool.
pub fn register_builtin(registry: &mut ToolRegistry) {
    registry.register(Arc::new(TimeNow));
}
