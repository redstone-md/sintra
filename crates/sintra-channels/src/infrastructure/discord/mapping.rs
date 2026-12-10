//! Turns Discord messages into inbound events. Pure, so it is tested without a network.

use crate::domain::addressing::GroupAddressing;
use crate::domain::event::{ConversationKind, InboundEvent, Modality};
use serenity::model::channel::{Message, MessageType};
use serenity::model::id::UserId;
use sintra_shared::{ChannelId, ConversationId};

/// Who the bot is, learned from the token's user when the adapter starts.
#[derive(Debug, Clone)]
pub(crate) struct BotIdentity {
    /// The bot's user id, to recognize replies to it and its own messages.
    pub id: UserId,
    /// `<@id>` and the legacy nickname form `<@!id>`, as mentions arrive in text.
    pub mentions: [String; 2],
}

impl BotIdentity {
    /// Identity of the bot user `id`.
    pub(crate) fn new(id: UserId) -> Self {
        Self {
            id,
            mentions: [format!("<@{id}>"), format!("<@!{id}>")],
        }
    }
}

/// The event for a text message meant for the assistant, or `None` for
/// messages to ignore: from bots (the assistant included), system messages,
/// messages without text, or guild messages without a mention, a reply to the
/// bot or the assistant's name.
pub(crate) fn to_event(
    channel: &ChannelId,
    message: &Message,
    me: &BotIdentity,
    addressing: &GroupAddressing,
) -> Option<InboundEvent> {
    let author = &message.author;
    if author.bot || author.system || author.id == me.id || message.webhook_id.is_some() {
        return None;
    }
    if !matches!(
        message.kind,
        MessageType::Regular | MessageType::InlineReply
    ) || message.content.trim().is_empty()
    {
        return None;
    }
    // Gateway messages carry a guild id everywhere except in direct messages.
    let (kind, text) = if message.guild_id.is_none() {
        let text = addressing.direct(&message.content, &me.mentions);
        (ConversationKind::Direct, text)
    } else {
        let replies_to_bot = message
            .referenced_message
            .as_ref()
            .is_some_and(|original| original.author.id == me.id);
        let text = addressing.accept(&message.content, &me.mentions, replies_to_bot)?;
        (ConversationKind::Group { members: None }, text)
    };
    let sender_name = message
        .member
        .as_ref()
        .and_then(|member| member.nick.clone())
        .unwrap_or_else(|| author.display_name().to_owned());
    Some(InboundEvent {
        channel: channel.clone(),
        conversation: ConversationId::new(message.channel_id.get().to_string()),
        kind,
        sender: author.id.get().to_string(),
        sender_name,
        text,
        modality: Modality::Text,
        voice: None,
        reply_handle: None,
    })
}

#[cfg(test)]
#[path = "mapping_tests.rs"]
mod tests;
