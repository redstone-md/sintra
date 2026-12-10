//! Saves voice rooms as they change and reads them back after a restart.

use crate::domain::snapshot::VoiceSnapshot;
use sintra_shared::StateStore;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

/// A pending write: the new snapshot of a guild, or `None` to forget it.
type Write = (u64, Option<String>);

/// The voice rooms' memory, one [`VoiceSnapshot`] per guild in the
/// [`StateStore`]. Writes go through a background task, so the audio path
/// never waits for the disk; writes queued while one runs are merged, the
/// last per guild winning. Cheap to clone.
#[derive(Clone)]
pub struct VoiceMemory {
    store: Arc<dyn StateStore>,
    max_age: Duration,
    writes: mpsc::UnboundedSender<Write>,
}

impl VoiceMemory {
    /// The state scope of voice snapshots.
    pub const SCOPE: &str = "voice";

    /// Starts the writer task; must run inside the Tokio runtime. Snapshots
    /// older than `max_age` are not recalled.
    pub fn new(store: Arc<dyn StateStore>, max_age: Duration) -> Self {
        let (writes, queue) = mpsc::unbounded_channel();
        tokio::spawn(write_behind(store.clone(), queue));
        Self {
            store,
            max_age,
            writes,
        }
    }

    /// Saves the state of `guild`'s room.
    pub fn remember(&self, guild: u64, snapshot: &VoiceSnapshot) {
        match serde_json::to_string(snapshot) {
            Ok(json) => {
                let _ = self.writes.send((guild, Some(json)));
            }
            Err(error) => tracing::warn!(%error, "cannot encode a voice snapshot"),
        }
    }

    /// Forgets `guild`'s room: the bot left on purpose and must not come back.
    pub fn forget(&self, guild: u64) {
        let _ = self.writes.send((guild, None));
    }

    /// The rooms saved within the age limit, by guild id. Unreadable
    /// entries are dropped.
    pub async fn recall(&self) -> Vec<(u64, VoiceSnapshot)> {
        let saved = match self.store.load(Self::SCOPE, Some(self.max_age)).await {
            Ok(saved) => saved,
            Err(error) => {
                tracing::warn!(error = %error.message(), "cannot read the saved voice rooms");
                return Vec::new();
            }
        };
        let mut rooms = Vec::new();
        for entry in saved {
            let decoded = entry
                .key
                .parse::<u64>()
                .ok()
                .zip(serde_json::from_str::<VoiceSnapshot>(&entry.value).ok());
            match decoded {
                Some(room) => rooms.push(room),
                None => {
                    tracing::warn!(key = %entry.key, "dropping an unreadable voice snapshot");
                    let _ = self.store.remove(Self::SCOPE, &entry.key).await;
                }
            }
        }
        rooms
    }
}

/// Applies queued writes in order until every [`VoiceMemory`] is dropped.
async fn write_behind(store: Arc<dyn StateStore>, mut queue: mpsc::UnboundedReceiver<Write>) {
    while let Some(first) = queue.recv().await {
        let mut batch: HashMap<u64, Option<String>> = HashMap::from([first]);
        while let Ok((guild, value)) = queue.try_recv() {
            batch.insert(guild, value);
        }
        for (guild, value) in batch {
            let key = guild.to_string();
            let written = match value {
                Some(json) => store.save(VoiceMemory::SCOPE, &key, json).await,
                None => store.remove(VoiceMemory::SCOPE, &key).await,
            };
            if let Err(error) = written {
                tracing::warn!(guild, error = %error.message(), "cannot save the voice room");
            }
        }
    }
}

#[cfg(test)]
#[path = "memory_tests.rs"]
mod tests;
