//! `memory.*` and `profile.set`: long-term facts and preferences of the
//! caller. Every call acts on `ctx.principal`, so a person only ever reads
//! and changes their own memory.

mod memory_tool;
mod profile_tool;

#[cfg(test)]
mod tests;

use crate::application::registry::ToolRegistry;
use crate::builtin::time::TimeNow;
use memory_tool::{MemoryKind, MemoryTool};
use profile_tool::ProfileTool;
use sintra_memory::MemoryService;
use std::sync::Arc;

/// Registers the memory tools, and `time.now` reading the caller's time zone.
pub fn register_memory(registry: &mut ToolRegistry, memory: Arc<MemoryService>) {
    for kind in [
        MemoryKind::Remember,
        MemoryKind::Recall,
        MemoryKind::Forget,
        MemoryKind::List,
    ] {
        registry.register(Arc::new(MemoryTool::new(kind, memory.clone())));
    }
    registry.register(Arc::new(ProfileTool::new(memory.clone())));
    registry.register(Arc::new(TimeNow::with_memory(memory)));
}
