//! The adapters that are running now, by channel id.

use sintra_channels::{Channel, OutboundMessage};
use sintra_shared::{ChannelId, ConversationId, DomainError};
use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};

/// Running channels. The supervisor adds and removes them; the host sends
/// replies through them.
#[derive(Default)]
pub struct ChannelRegistry {
    channels: RwLock<HashMap<ChannelId, Arc<dyn Channel>>>,
}

impl ChannelRegistry {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes a started channel reachable.
    pub fn insert(&self, channel: Arc<dyn Channel>) {
        let id = channel.id().clone();
        self.write().insert(id, channel);
    }

    /// Removes a channel that is stopping.
    pub fn remove(&self, id: &ChannelId) -> Option<Arc<dyn Channel>> {
        self.write().remove(id)
    }

    /// A running channel.
    pub fn get(&self, id: &ChannelId) -> Option<Arc<dyn Channel>> {
        self.channels
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(id)
            .cloned()
    }

    /// Sends a reply through a running channel.
    pub async fn send(
        &self,
        id: &ChannelId,
        conversation: ConversationId,
        text: String,
    ) -> Result<(), DomainError> {
        let channel = self
            .get(id)
            .ok_or_else(|| DomainError::unavailable(format!("channel {id} is not running")))?;
        channel.send(OutboundMessage { conversation, text }).await
    }

    fn write(&self) -> std::sync::RwLockWriteGuard<'_, HashMap<ChannelId, Arc<dyn Channel>>> {
        self.channels
            .write()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
