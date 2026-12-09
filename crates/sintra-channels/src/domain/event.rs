//! Messages between channels and the agent.

use serde::{Deserialize, Serialize};
use sintra_shared::{ChannelId, ConversationId, Locale};

/// How the input arrived.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Modality {
    /// Typed text.
    Text,
    /// Transcribed speech.
    Voice,
}

/// Voice-specific facts about an utterance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceMeta {
    /// Recognized language.
    pub locale: Locale,
    /// Whether the name "Sintra" was spoken.
    pub addressed: bool,
    /// People in the voice room, the audience of a spoken reply.
    pub room_size: usize,
}

/// Something a person said or wrote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InboundEvent {
    /// Source channel.
    pub channel: ChannelId,
    /// Conversation inside the channel.
    pub conversation: ConversationId,
    /// Platform user id of the sender, resolved to a principal by identity.
    pub sender: String,
    /// Display name, for attribution in shared rooms.
    pub sender_name: String,
    /// The text or transcript.
    pub text: String,
    /// Text or voice.
    pub modality: Modality,
    /// Set for voice input.
    pub voice: Option<VoiceMeta>,
}

/// A reply to deliver.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutboundMessage {
    /// Target conversation.
    pub conversation: ConversationId,
    /// Reply text; voice channels speak it.
    pub text: String,
}
