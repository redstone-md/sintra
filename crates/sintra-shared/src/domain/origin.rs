//! Where a request came from on a chat platform.

use crate::domain::ids::{ChannelId, ConversationId};
use serde::{Deserialize, Serialize};

/// The platform account and conversation behind a request, so a tool can act
/// where the person is: for example play into their Discord voice channel.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Origin {
    /// Channel the request arrived on, such as `discord`.
    pub channel: ChannelId,
    /// Conversation inside the channel: a text channel, a DM or a voice room.
    pub conversation: ConversationId,
    /// Platform user id of the sender.
    pub sender: String,
    /// For a spoken request, the voice room's opaque reply route, so a
    /// later answer (a reminder) can be spoken in the same room.
    #[serde(default)]
    pub voice: Option<String>,
}
