//! Conversation history kept in memory.

use crate::domain::history::{HistoryError, HistoryStore, trim_history};
use async_trait::async_trait;
use sintra_llm::Message;
use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

/// Bounded sessions: the oldest session is dropped when full, and each keeps
/// only its latest messages. Lost on restart; [`SqliteHistory`](crate::SqliteHistory)
/// keeps them on disk.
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

    fn lock(&self) -> std::sync::MutexGuard<'_, VecDeque<(String, Vec<Message>)>> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[async_trait]
impl HistoryStore for SessionStore {
    async fn history(&self, key: &str) -> Result<Vec<Message>, HistoryError> {
        Ok(self
            .lock()
            .iter()
            .find(|(sid, _)| sid == key)
            .map(|(_, h)| h.clone())
            .unwrap_or_default())
    }

    async fn save(&self, key: &str, mut history: Vec<Message>) -> Result<(), HistoryError> {
        trim_history(&mut history, self.max_messages);
        let mut sessions = self.lock();
        sessions.retain(|(sid, _)| sid != key);
        sessions.push_back((key.to_owned(), history));
        while sessions.len() > self.max_sessions {
            sessions.pop_front();
        }
        Ok(())
    }

    async fn remove(&self, key: &str) -> Result<(), HistoryError> {
        self.lock().retain(|(sid, _)| sid != key);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::SessionStore;
    use crate::HistoryStore;
    use sintra_llm::{Message, Role};

    #[tokio::test]
    async fn trimming_never_starts_with_a_tool_result() {
        let store = SessionStore::new(2, 3);
        let history = vec![
            Message::text(Role::User, "a"),
            Message::text(Role::Assistant, ""),
            Message::text(Role::Tool, "r"),
            Message::text(Role::Assistant, "b"),
            Message::text(Role::User, "c"),
            Message::text(Role::Assistant, "d"),
        ];
        store.save("s", history).await.unwrap();
        let kept = store.history("s").await.unwrap();
        assert_eq!(kept[0].role, Role::User);
        assert_eq!(kept.len(), 2);

        store.save("t", Vec::new()).await.unwrap();
        store.save("u", Vec::new()).await.unwrap();
        assert!(
            store.history("s").await.unwrap().is_empty(),
            "oldest session is dropped"
        );
    }
}
