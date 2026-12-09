//! One agent turn at a time per conversation; others wait their turn.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use tokio::sync::{Mutex as TurnLock, OwnedMutexGuard};

/// A lock per conversation key, created on demand and dropped when idle.
#[derive(Default)]
pub(crate) struct ConversationLanes {
    lanes: Mutex<HashMap<String, Arc<TurnLock<()>>>>,
}

impl ConversationLanes {
    /// Waits until no other turn of `key` runs. The turn lasts while the guard lives.
    pub(crate) async fn enter(&self, key: &str) -> OwnedMutexGuard<()> {
        let lane = {
            let mut lanes = self.lanes.lock().unwrap_or_else(PoisonError::into_inner);
            // A lane only this map holds has no running or waiting turn.
            lanes.retain(|_, lane| Arc::strong_count(lane) > 1);
            lanes.entry(key.to_owned()).or_default().clone()
        };
        lane.lock_owned().await
    }
}
