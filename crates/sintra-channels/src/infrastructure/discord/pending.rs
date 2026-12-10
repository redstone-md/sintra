//! Deferred interactions waiting for the host's reply.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long Discord accepts edits of a deferred response.
const TOKEN_LIFETIME: Duration = Duration::from_secs(14 * 60);

/// Interaction tokens by interaction id. A token lets anyone answer for the
/// bot for 15 minutes, so it stays inside the adapter: the host only sees the
/// id, as the event's reply handle, and tokens are never logged.
#[derive(Default)]
pub(crate) struct PendingInteractions {
    tokens: Mutex<HashMap<String, (String, Instant)>>,
}

impl PendingInteractions {
    /// Remembers the token of a deferred interaction, dropping expired ones.
    pub(crate) fn insert(&self, id: String, token: String) {
        let mut tokens = self.tokens.lock().unwrap_or_else(PoisonError::into_inner);
        tokens.retain(|_, (_, at)| at.elapsed() < TOKEN_LIFETIME);
        tokens.insert(id, (token, Instant::now()));
    }

    /// The token for interaction `id`, once: the first reply completes it.
    /// `None` when unknown or expired; the reply then goes out as a message.
    pub(crate) fn take(&self, id: &str) -> Option<String> {
        let mut tokens = self.tokens.lock().unwrap_or_else(PoisonError::into_inner);
        tokens
            .remove(id)
            .filter(|(_, at)| at.elapsed() < TOKEN_LIFETIME)
            .map(|(token, _)| token)
    }
}
