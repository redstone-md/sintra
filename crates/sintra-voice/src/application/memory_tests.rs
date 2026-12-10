//! The voice memory over an in-memory state store.

use super::VoiceMemory;
use crate::domain::snapshot::VoiceSnapshot;
use async_trait::async_trait;
use sintra_shared::{DomainError, SavedState, StateStore};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Default)]
struct Store(Mutex<BTreeMap<String, String>>);

#[async_trait]
impl StateStore for Store {
    async fn load(&self, _: &str, _: Option<Duration>) -> Result<Vec<SavedState>, DomainError> {
        let rows = self.0.lock().unwrap();
        Ok(rows
            .iter()
            .map(|(key, value)| SavedState {
                key: key.clone(),
                value: value.clone(),
                age: Duration::ZERO,
            })
            .collect())
    }

    async fn save(&self, _: &str, key: &str, value: String) -> Result<(), DomainError> {
        self.0.lock().unwrap().insert(key.to_owned(), value);
        Ok(())
    }

    async fn remove(&self, _: &str, key: &str) -> Result<(), DomainError> {
        self.0.lock().unwrap().remove(key);
        Ok(())
    }
}

fn room(channel: u64) -> VoiceSnapshot {
    VoiceSnapshot {
        channel,
        volume: 50,
        muted_from: None,
        paused: false,
        queue: Vec::new(),
        position_ms: 0,
    }
}

/// Lets the writer task catch up.
async fn settle() {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

#[tokio::test]
async fn leaving_on_purpose_forgets_the_room_and_a_crash_keeps_it() {
    let store = Arc::new(Store::default());
    let memory = VoiceMemory::new(store.clone(), Duration::from_secs(3600));
    memory.remember(1, &room(10));
    memory.remember(2, &room(20));
    memory.remember(2, &room(21));
    memory.forget(1);
    store
        .save(VoiceMemory::SCOPE, "x", "{".into())
        .await
        .unwrap();
    settle().await;
    // A new process reads what the old one left.
    let after_restart = VoiceMemory::new(store.clone(), Duration::from_secs(3600));
    assert_eq!(after_restart.recall().await, vec![(2, room(21))]);
    assert!(
        !store.0.lock().unwrap().contains_key("x"),
        "garbage dropped"
    );
}
