//! Tools that ship with Sintra. Each group of everyday tools lives in its
//! own module and is switched on in `[tools]`.

mod browser;
mod calc;
mod clock;
mod common;
mod everyday;
mod lichess;
mod memory;
mod notes;
mod recording;
mod schedule;
mod sound;
mod time;
mod voice;
mod voice_choice;
mod watch;
mod weather;
mod web;

use crate::application::registry::ToolRegistry;
use std::sync::Arc;

pub use browser::{PublicAddressGuard, register_browser};
pub use everyday::{Everyday, register_everyday};
pub use lichess::register_lichess;
pub use memory::register_memory;
pub use recording::register_recording;
pub use schedule::register_schedule;
pub use sound::register_sound;
pub use time::TimeNow;
pub use voice::register_voice;
pub use watch::{PageReader, register_watch};
pub use web::guarded_downloader;

/// Registers every built-in tool that needs no configuration.
pub fn register_builtin(registry: &mut ToolRegistry) {
    registry.register(Arc::new(TimeNow::default()));
}
