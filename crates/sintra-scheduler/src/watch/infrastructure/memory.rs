//! Watches in memory, for tests and runs without a database.

use crate::watch::domain::ports::{WatchFilter, WatchStore};
use crate::watch::domain::watch::{Watch, WatchId};
use async_trait::async_trait;
use jiff::Timestamp;
use sintra_shared::DomainError;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A [`WatchStore`] that forgets everything on restart.
#[derive(Default)]
pub struct MemoryWatches {
    watches: Mutex<BTreeMap<WatchId, Watch>>,
}

impl MemoryWatches {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<WatchId, Watch>> {
        self.watches.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[async_trait]
impl WatchStore for MemoryWatches {
    async fn insert(&self, mut watch: Watch) -> Result<Watch, DomainError> {
        let mut watches = self.lock();
        watch.id = WatchId(watches.keys().next_back().map_or(1, |id| id.0 + 1));
        watches.insert(watch.id, watch.clone());
        Ok(watch)
    }

    async fn update(&self, watch: &Watch) -> Result<(), DomainError> {
        self.lock().insert(watch.id, watch.clone());
        Ok(())
    }

    async fn get(&self, id: WatchId) -> Result<Option<Watch>, DomainError> {
        Ok(self.lock().get(&id).cloned())
    }

    async fn list(&self, filter: &WatchFilter) -> Result<Vec<Watch>, DomainError> {
        Ok(self
            .lock()
            .values()
            .filter(|w| !filter.active_only || w.is_active())
            .filter(|w| filter.owner.as_ref().is_none_or(|o| w.belongs_to(o)))
            .cloned()
            .collect())
    }

    async fn prune(&self, before: Timestamp) -> Result<usize, DomainError> {
        let mut watches = self.lock();
        let old = watches.len();
        watches.retain(|_, w| w.is_active() || w.last_check.unwrap_or(w.created_at) >= before);
        Ok(old - watches.len())
    }
}
