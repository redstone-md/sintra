//! One cancellation token per conversation, held while its turn runs.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tokio_util::sync::CancellationToken;

/// The turns running now, by conversation key. Turns of one conversation run
/// one at a time, so a key holds at most one token.
#[derive(Default)]
pub(crate) struct RunningTurns {
    tokens: Mutex<HashMap<String, (u64, CancellationToken)>>,
    next: AtomicU64,
}

impl RunningTurns {
    /// Registers a turn of `key`; it stays registered until the guard drops.
    pub(crate) fn begin(&self, key: &str) -> TurnGuard<'_> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let token = CancellationToken::new();
        self.lock().insert(key.to_owned(), (id, token.clone()));
        TurnGuard {
            turns: self,
            key: key.to_owned(),
            id,
            token,
        }
    }

    /// Cancels the turn of `key`; `false` when none runs.
    pub(crate) fn cancel(&self, key: &str) -> bool {
        match self.lock().remove(key) {
            Some((_, token)) => {
                token.cancel();
                true
            }
            None => false,
        }
    }

    /// Whether a turn of `key` runs now.
    pub(crate) fn is_running(&self, key: &str) -> bool {
        self.lock().contains_key(key)
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, (u64, CancellationToken)>> {
        self.tokens.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A registered turn; unregisters it on drop.
pub struct TurnGuard<'a> {
    turns: &'a RunningTurns,
    key: String,
    id: u64,
    token: CancellationToken,
}

impl TurnGuard<'_> {
    /// Fires when `/stop` cancels the turn.
    pub fn token(&self) -> &CancellationToken {
        &self.token
    }
}

impl Drop for TurnGuard<'_> {
    fn drop(&mut self) {
        let mut tokens = self.turns.lock();
        // A later turn of the same key may have registered meanwhile; keep it.
        if tokens.get(&self.key).is_some_and(|(id, _)| *id == self.id) {
            tokens.remove(&self.key);
        }
    }
}
