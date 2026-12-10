//! Delivers scheduler messages through the running chat channels.

use crate::application::registry::ChannelRegistry;
use async_trait::async_trait;
use sintra_channels::{OutboundMessage, announce_handle, direct_conversation};
use sintra_scheduler::{DeliveryPort, Route};
use sintra_shared::DomainError;
use std::sync::Arc;
use std::time::Duration;

/// Longest wait for one delivery, so a stalled platform does not hold the
/// scheduler; the next route is tried instead.
const DELIVERY_TIMEOUT: Duration = Duration::from_secs(60);

/// The [`DeliveryPort`] over the channels that are running now.
pub struct ChannelDelivery {
    channels: Arc<ChannelRegistry>,
}

impl ChannelDelivery {
    /// Delivers through `channels`.
    pub fn new(channels: Arc<ChannelRegistry>) -> Self {
        Self { channels }
    }
}

#[async_trait]
impl DeliveryPort for ChannelDelivery {
    async fn deliver(&self, route: &Route, text: &str) -> Result<(), DomainError> {
        let (channel, message) = match route {
            Route::Chat {
                channel,
                conversation,
            } => (channel, outbound(conversation.clone(), text, None)),
            Route::Direct { channel, user } => {
                (channel, outbound(direct_conversation(user), text, None))
            }
            Route::Voice {
                channel,
                room,
                user,
            } => {
                let handle = announce_handle(room.as_deref(), user);
                (
                    channel,
                    outbound(direct_conversation(user), text, Some(handle)),
                )
            }
        };
        tokio::time::timeout(DELIVERY_TIMEOUT, self.channels.send(channel, message))
            .await
            .map_err(|_| DomainError::unavailable("delivery timed out"))?
    }
}

fn outbound(
    conversation: sintra_shared::ConversationId,
    text: &str,
    reply_handle: Option<String>,
) -> OutboundMessage {
    OutboundMessage {
        conversation,
        text: text.to_owned(),
        reply_handle,
    }
}
