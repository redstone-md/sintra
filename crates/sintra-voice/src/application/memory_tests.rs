//! The voice memory over an in-memory state store.

use super::VoiceMemory;
use crate::application::test_store::Store;
use crate::domain::snapshot::VoiceSnapshot;
use sintra_shared::StateStore;
use std::sync::Arc;
use std::time::Duration;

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
