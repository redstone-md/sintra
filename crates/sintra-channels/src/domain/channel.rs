//! The port every channel adapter implements.

use crate::domain::caps::Caps;
use crate::domain::event::{InboundEvent, OutboundMessage};
use async_trait::async_trait;
use sintra_shared::{ChannelId, DomainError};

/// Where a channel pushes inbound events. Implemented by the agent's session queue.
#[async_trait]
pub trait InboundSink: Send + Sync {
    /// Accepts one event.
    async fn push(&self, event: InboundEvent);
}

/// A messaging or voice platform adapter.
#[async_trait]
pub trait Channel: Send + Sync {
    /// Configured id, such as `discord`.
    fn id(&self) -> &ChannelId;

    /// What the channel can do.
    fn caps(&self) -> Caps;

    /// Connects and forwards events to the sink until `stop` is called.
    async fn start(&self, sink: std::sync::Arc<dyn InboundSink>) -> Result<(), DomainError>;

    /// Delivers a reply.
    async fn send(&self, message: OutboundMessage) -> Result<(), DomainError>;

    /// Disconnects.
    async fn stop(&self) -> Result<(), DomainError>;
}
