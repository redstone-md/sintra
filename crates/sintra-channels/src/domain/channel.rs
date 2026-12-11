//! The port every channel adapter implements.

use crate::domain::caps::Caps;
use crate::domain::event::{InboundEvent, OutboundMessage};
use crate::domain::stream::ReplyStream;
use async_trait::async_trait;
use sintra_shared::{ChannelId, ConversationId, DomainError};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

/// Where a channel pushes inbound events. Implemented by the channel host.
#[async_trait]
pub trait InboundSink: Send + Sync {
    /// Accepts one event. Returns at once: the work runs in the background, so
    /// an adapter's receive loop never waits for the LLM.
    async fn push(&self, event: InboundEvent);

    /// Records `event`, a request the adapter answered itself with `reply`
    /// and no agent turn, such as a fast music command, so later turns of
    /// its conversation know what was done.
    async fn answered(&self, _event: InboundEvent, _reply: &str) {}

    /// Whether events from `sender` would be answered. Adapters ask before
    /// costly per-event work, such as a group's member count, so senders the
    /// host ignores cost no platform call.
    fn knows(&self, _channel: &ChannelId, _sender: &str) -> bool {
        true
    }

    /// Whether `sender` may run an action needing `capability` without a
    /// turn, such as a voice command, when `audience` people hear the result.
    /// Only a plain allow counts: there is no one to confirm a fast command.
    fn permits(
        &self,
        channel: &ChannelId,
        sender: &str,
        _capability: &str,
        _audience: usize,
    ) -> bool {
        self.knows(channel, sender)
    }

    /// Reply language of `sender`, when `acl.toml` sets one.
    fn locale(&self, _channel: &ChannelId, _sender: &str) -> Option<sintra_shared::Locale> {
        None
    }

    /// `acl.toml` person id of a listed `sender`, such as `alex`; `None`
    /// for guests and strangers. Labels a recording's layers.
    fn person(&self, _channel: &ChannelId, _sender: &str) -> Option<String> {
        None
    }
}

/// A messaging or voice platform adapter.
#[async_trait]
pub trait Channel: Send + Sync {
    /// Configured id, such as `discord`.
    fn id(&self) -> &ChannelId;

    /// What the channel can do.
    fn caps(&self) -> Caps;

    /// Connects and returns once the platform accepted the token; events are
    /// then forwarded to the sink from a background task until `stop`.
    async fn start(&self, sink: std::sync::Arc<dyn InboundSink>) -> Result<(), DomainError>;

    /// Delivers a reply, split into as many messages as the platform needs.
    async fn send(&self, message: OutboundMessage) -> Result<(), DomainError>;

    /// A stream for the reply to the event that carried `handle`, when the
    /// channel delivers that reply while it is written (a voice room speaks
    /// it sentence by sentence). The channel may fire `cancel` to stop the
    /// turn, for example when a listener talks over the reply. `None`, the
    /// default, delivers the reply whole through [`send`](Self::send).
    async fn reply_stream(
        &self,
        _handle: &str,
        _cancel: CancellationToken,
    ) -> Option<Arc<dyn ReplyStream>> {
        None
    }

    /// Shows that a reply is being prepared. The host repeats it every few
    /// seconds during a turn; adapters without such a signal keep the default.
    async fn typing(&self, _conversation: &ConversationId) -> Result<(), DomainError> {
        Ok(())
    }

    /// Why the background connection has failed since `start`, if it has.
    /// Polled by the supervisor for the status; must not contain secrets.
    fn failure(&self) -> Option<String> {
        None
    }

    /// Disconnects.
    async fn stop(&self) -> Result<(), DomainError>;
}
