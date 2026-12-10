//! The dashboard's view of the watches: every watch, and cancelling one.

use crate::domain::error::GatewayError;
use crate::domain::watch::{WatchDto, WatchesDto};
use sintra_scheduler::{WatchId, Watcher};
use std::sync::Arc;

/// `/watches` use cases, as the owner who holds the gateway token.
pub struct WatchService {
    watcher: Arc<Watcher>,
}

impl WatchService {
    /// Creates the service.
    pub fn new(watcher: Arc<Watcher>) -> Self {
        Self { watcher }
    }

    /// Every watch, active ones first, then the most recent.
    pub async fn list(&self) -> Result<WatchesDto, GatewayError> {
        let mut watches = self.watcher.list_all().await?;
        watches.sort_by_key(|w| (!w.is_active(), std::cmp::Reverse(w.id)));
        Ok(WatchesDto {
            enabled: self.watcher.settings().enabled,
            watches: watches.iter().map(WatchDto::from).collect(),
        })
    }

    /// Cancels an active watch.
    pub async fn cancel(&self, id: i64) -> Result<WatchDto, GatewayError> {
        let watch = self.watcher.cancel_any(WatchId(id)).await?;
        Ok(WatchDto::from(&watch))
    }
}
