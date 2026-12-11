//! Where conversation history is kept between turns.

use async_trait::async_trait;
use sintra_llm::{Message, Role};

/// Why history could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum HistoryError {
    /// The database failed; the message names the operation, never the content.
    #[error("history storage failed: {0}")]
    Storage(String),
}

/// History of conversations by key, such as `dashboard:<session>` or
/// `telegram:<chat id>`. Implementations trim each history with
/// [`trim_history`] and keep a bounded number of conversations.
#[async_trait]
pub trait HistoryStore: Send + Sync {
    /// Earlier messages of a conversation; empty for an unknown one.
    async fn history(&self, key: &str) -> Result<Vec<Message>, HistoryError>;

    /// Replaces a conversation's history and marks it most recently used.
    async fn save(&self, key: &str, history: Vec<Message>) -> Result<(), HistoryError>;

    /// Forgets a conversation; an unknown key is not an error.
    async fn remove(&self, key: &str) -> Result<(), HistoryError>;
}

/// Keeps at most `max` messages, starting at a user message, so no tool result
/// is left without the call that produced it. A leading system message is the
/// conversation summary and always stays.
pub fn trim_history(history: &mut Vec<Message>, max: usize) {
    if history.len() <= max {
        return;
    }
    let note = usize::from(history.first().is_some_and(|m| m.role == Role::System));
    let mut start = (history.len() + note).saturating_sub(max).max(note);
    while start < history.len() && history[start].role != Role::User {
        start += 1;
    }
    history.drain(note..start);
}

/// Ends a reply the listener cut off; the voice prompt explains it to the model.
const INTERRUPTED: &str = "[interrupted]";

/// Records a turn a listener interrupted: the request and the part of the
/// reply they heard, marked so the model knows it was cut off there. With
/// nothing heard the mark alone says the request is still unanswered.
pub fn record_interrupted(history: &mut Vec<Message>, request: &str, heard: &str) {
    history.push(Message::text(Role::User, request));
    let reply = match heard.trim() {
        "" => INTERRUPTED.to_owned(),
        heard => format!("{heard} {INTERRUPTED}"),
    };
    history.push(Message::text(Role::Assistant, reply));
}

/// Starts the reply of a command Sintra ran without the model; the system
/// prompt explains it.
const QUICK_COMMAND: &str = "[quick command]";

/// Records a command answered without the model, such as «включи джаз» on
/// the fast path, with what Sintra said back, so a later turn knows the
/// music was started by Sintra and does not deny it.
pub fn record_quick_command(history: &mut Vec<Message>, request: &str, reply: &str) {
    history.push(Message::text(Role::User, request));
    let reply = match reply.trim() {
        "" => QUICK_COMMAND.to_owned(),
        reply => format!("{QUICK_COMMAND} {reply}"),
    };
    history.push(Message::text(Role::Assistant, reply));
}
