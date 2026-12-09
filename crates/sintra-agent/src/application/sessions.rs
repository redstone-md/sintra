//! Conversation history kept in memory per session.

use sintra_llm::{Message, Role};
use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

/// Bounded sessions: the oldest session is dropped when full, and each keeps
/// only its latest messages. Persistent memory arrives with SQLite (M1).
pub struct SessionStore {
    max_sessions: usize,
    max_messages: usize,
    sessions: Mutex<VecDeque<(String, Vec<Message>)>>,
}

impl SessionStore {
    /// Creates a store.
    pub fn new(max_sessions: usize, max_messages: usize) -> Self {
        Self {
            max_sessions,
            max_messages,
            sessions: Mutex::new(VecDeque::new()),
        }
    }

    /// A new random session id.
    pub fn new_id() -> String {
        uuid::Uuid::new_v4().simple().to_string()
    }

    /// The history of a session; empty for an unknown one.
    pub fn history(&self, id: &str) -> Vec<Message> {
        let sessions = self.lock();
        sessions
            .iter()
            .find(|(sid, _)| sid == id)
            .map(|(_, h)| h.clone())
            .unwrap_or_default()
    }

    /// Stores a session's history as most recently used.
    pub fn save(&self, id: &str, mut history: Vec<Message>) {
        trim(&mut history, self.max_messages);
        let mut sessions = self.lock();
        sessions.retain(|(sid, _)| sid != id);
        sessions.push_back((id.to_owned(), history));
        while sessions.len() > self.max_sessions {
            sessions.pop_front();
        }
    }

    /// Forgets a session.
    pub fn remove(&self, id: &str) {
        self.lock().retain(|(sid, _)| sid != id);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, VecDeque<(String, Vec<Message>)>> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Keeps at most `max` messages, starting at a user message, so no tool result
/// is left without the call that produced it.
fn trim(history: &mut Vec<Message>, max: usize) {
    if history.len() <= max {
        return;
    }
    let mut start = history.len() - max;
    while start < history.len() && history[start].role != Role::User {
        start += 1;
    }
    history.drain(..start);
}

#[cfg(test)]
mod tests {
    use super::SessionStore;
    use sintra_llm::{Message, Role};

    #[test]
    fn trimming_never_starts_with_a_tool_result() {
        let store = SessionStore::new(2, 3);
        let history = vec![
            Message::text(Role::User, "a"),
            Message::text(Role::Assistant, ""),
            Message::text(Role::Tool, "r"),
            Message::text(Role::Assistant, "b"),
            Message::text(Role::User, "c"),
            Message::text(Role::Assistant, "d"),
        ];
        store.save("s", history);
        let kept = store.history("s");
        assert_eq!(kept[0].role, Role::User);
        assert_eq!(kept.len(), 2);

        store.save("t", Vec::new());
        store.save("u", Vec::new());
        assert!(store.history("s").is_empty(), "oldest session is dropped");
    }
}
