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

/// Where a conversation happens, which decides how many people read a reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationKind {
    /// A private chat with one person.
    Direct,
    /// A group, guild channel or thread.
    Group {
        /// Members, when the platform reports them cheaply.
        members: Option<usize>,
    },
}

/// Something a person said or wrote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InboundEvent {
    /// Source channel.
    pub channel: ChannelId,
    /// Conversation inside the channel.
    pub conversation: ConversationId,
    /// Private chat or group.
    pub kind: ConversationKind,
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
    /// An opaque handle the adapter attached, such as a deferred Discord
    /// interaction; copy it into the reply so the adapter completes it.
    #[serde(default)]
    pub reply_handle: Option<String>,
}

impl InboundEvent {
    /// People who read or hear the reply: the voice room size, 1 in a direct
    /// chat, the member count of a group, or `usize::MAX` when a group's size
    /// is unknown, so every `max_audience` limit denies rather than guesses.
    pub fn audience(&self) -> usize {
        if let Some(voice) = &self.voice {
            return voice.room_size.max(1);
        }
        match self.kind {
            ConversationKind::Direct => 1,
            ConversationKind::Group { members } => members.map_or(usize::MAX, |n| n.max(2)),
        }
    }
}

/// A reply to deliver.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutboundMessage {
    /// Target conversation.
    pub conversation: ConversationId,
    /// Reply text; voice channels speak it.
    pub text: String,
    /// The [`InboundEvent::reply_handle`] this answers, if any.
    #[serde(default)]
    pub reply_handle: Option<String>,
}

impl OutboundMessage {
    /// The reply to `event`, carrying its reply handle.
    pub fn reply(event: &InboundEvent, text: String) -> Self {
        Self {
            conversation: event.conversation.clone(),
            text,
            reply_handle: event.reply_handle.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ConversationKind, InboundEvent, Modality};
    use sintra_shared::{ChannelId, ConversationId};

    #[test]
    fn an_unknown_group_is_never_treated_as_private() {
        let event = |kind| InboundEvent {
            channel: ChannelId::new("telegram"),
            conversation: ConversationId::new("1"),
            kind,
            sender: "1".into(),
            sender_name: "A".into(),
            text: "hi".into(),
            modality: Modality::Text,
            voice: None,
            reply_handle: None,
        };
        assert_eq!(event(ConversationKind::Direct).audience(), 1);
        assert_eq!(
            event(ConversationKind::Group { members: None }).audience(),
            usize::MAX
        );
        assert_eq!(
            event(ConversationKind::Group { members: Some(1) }).audience(),
            2
        );
        assert_eq!(
            event(ConversationKind::Group { members: Some(7) }).audience(),
            7
        );
    }
}
