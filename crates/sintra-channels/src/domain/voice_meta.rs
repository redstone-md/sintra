//! Voice facts about an utterance: who said it, who else is in the room,
//! and the phrases said while Sintra was busy that it answers together.

use super::event::{InboundEvent, Modality};
use serde::{Deserialize, Serialize};
use sintra_shared::Locale;

/// Most phrases one turn carries from people who spoke while Sintra was
/// busy. Several people talking for one reply rarely say more; past this
/// the oldest go, so a stuck turn cannot grow the prompt without bound.
pub const MAX_EARLIER: usize = 24;

/// A person in a voice room, as the platform names them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomMember {
    /// Platform user id, resolved to a principal by identity.
    pub sender: String,
    /// Platform display name, used when `acl.toml` gives no name.
    pub name: String,
}

/// A phrase someone said while an earlier turn was running.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceLine {
    /// Who said it.
    pub speaker: RoomMember,
    /// The transcript.
    pub text: String,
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
    /// The people in the room besides bots, so the model knows who hears it.
    #[serde(default)]
    pub present: Vec<RoomMember>,
    /// Phrases said to Sintra while it was busy, oldest first; this turn
    /// answers them together with its own text.
    #[serde(default)]
    pub earlier: Vec<VoiceLine>,
}

impl InboundEvent {
    /// Whether `later` may carry this event as an earlier phrase: both are
    /// voice in the same conversation.
    pub fn batches_with(&self, later: &InboundEvent) -> bool {
        self.modality == Modality::Voice
            && later.modality == Modality::Voice
            && self.voice.is_some()
            && later.voice.is_some()
            && self.channel == later.channel
            && self.conversation == later.conversation
    }

    /// `self`, a later phrase, carrying `earlier` and the phrases it already
    /// carried, so one turn answers them all in the order they were said.
    /// Callers check [`batches_with`](Self::batches_with) first; anything
    /// else is returned unchanged.
    pub fn after(mut self, earlier: InboundEvent) -> InboundEvent {
        if !earlier.batches_with(&self) {
            return self;
        }
        let line = VoiceLine {
            speaker: RoomMember {
                sender: earlier.sender,
                name: earlier.sender_name,
            },
            text: earlier.text,
        };
        let Some(before) = earlier.voice else {
            return self;
        };
        if let Some(voice) = self.voice.as_mut() {
            voice.addressed |= before.addressed;
            let mut lines = before.earlier;
            lines.push(line);
            lines.append(&mut voice.earlier);
            let excess = lines.len().saturating_sub(MAX_EARLIER);
            lines.drain(..excess);
            voice.earlier = lines;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{RoomMember, VoiceMeta};
    use crate::domain::event::{ConversationKind, InboundEvent, Modality};
    use sintra_shared::{ChannelId, ConversationId, Locale};

    fn said(sender: &str, text: &str, addressed: bool) -> InboundEvent {
        InboundEvent {
            channel: ChannelId::new("discord"),
            conversation: ConversationId::new("room"),
            kind: ConversationKind::Group { members: Some(3) },
            sender: sender.into(),
            sender_name: format!("N{sender}"),
            text: text.into(),
            modality: Modality::Voice,
            voice: Some(VoiceMeta {
                locale: Locale::En,
                addressed,
                room_size: 3,
                present: Vec::new(),
                earlier: Vec::new(),
            }),
            reply_handle: None,
        }
    }

    #[test]
    fn a_batch_keeps_every_phrase_in_the_order_said() {
        let batch = said("3", "c", false).after(said("2", "b", false).after(said("1", "a", true)));
        let voice = batch.voice.unwrap();
        let lines: Vec<(&str, &str)> = voice
            .earlier
            .iter()
            .map(|l| (l.speaker.sender.as_str(), l.text.as_str()))
            .collect();
        assert_eq!(lines, [("1", "a"), ("2", "b")]);
        assert_eq!(batch.text, "c");
        assert!(voice.addressed, "one addressed phrase addresses the batch");
        assert_eq!(
            voice.earlier[0].speaker,
            RoomMember {
                sender: "1".into(),
                name: "N1".into()
            }
        );
    }
}
