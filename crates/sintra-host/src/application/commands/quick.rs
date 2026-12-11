//! Commands answered without the model, kept until the conversation's next
//! turn adds them to its history.

use super::CommandService;
use sintra_agent::record_quick_command;
use sintra_llm::Message;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Quick commands by conversation key, waiting for the next turn. They are
/// not written to the store at once: a turn running now saves the history
/// it loaded before, which would drop them.
#[derive(Default)]
pub(crate) struct QuickNotes {
    waiting: Mutex<HashMap<String, Vec<Message>>>,
}

impl QuickNotes {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, Vec<Message>>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn take(&self, key: &str) -> Vec<Message> {
        self.lock().remove(key).unwrap_or_default()
    }
}

impl CommandService {
    /// Notes that conversation `key` got `reply` to `request` without the
    /// model, such as a fast music command, so the next turn knows it.
    pub fn note_quick_command(&self, key: &str, request: &str, reply: &str) {
        let mut notes = self.quick.lock();
        record_quick_command(notes.entry(key.to_owned()).or_default(), request, reply);
    }
}
