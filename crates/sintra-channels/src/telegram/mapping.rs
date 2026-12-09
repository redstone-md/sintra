//! Turns Telegram messages into inbound events. Pure, so it is tested without a network.

use crate::domain::addressing::GroupAddressing;
use crate::domain::event::{ConversationKind, InboundEvent, Modality};
use sintra_shared::{ChannelId, ConversationId};
use teloxide::types::{Message, UserId};

/// Who the bot is, learned from `getMe` when the adapter starts.
#[derive(Debug, Clone)]
pub(crate) struct BotIdentity {
    /// The bot's user id, to recognize replies to it.
    pub id: UserId,
    /// `@username`, as people mention the bot.
    pub mention: String,
}

/// The event for a text message meant for the assistant, or `None` for
/// messages to ignore: from bots, without text, in channels, or in a group
/// without a mention, a reply to the bot or the assistant's name.
pub(crate) fn to_event(
    channel: &ChannelId,
    message: &Message,
    me: &BotIdentity,
    addressing: &GroupAddressing,
) -> Option<InboundEvent> {
    let sender = message.from.as_ref().filter(|user| !user.is_bot)?;
    let text = message.text()?;
    if message.chat.is_channel() {
        return None;
    }
    let mentions = std::slice::from_ref(&me.mention);
    let (kind, text) = if message.chat.is_private() {
        (ConversationKind::Direct, addressing.direct(text, mentions))
    } else {
        let replies_to_bot = message
            .reply_to_message()
            .and_then(|original| original.from.as_ref())
            .is_some_and(|author| author.id == me.id);
        let text = addressing.accept(text, mentions, replies_to_bot)?;
        (ConversationKind::Group { members: None }, text)
    };
    Some(InboundEvent {
        channel: channel.clone(),
        conversation: ConversationId::new(message.chat.id.0.to_string()),
        kind,
        sender: sender.id.0.to_string(),
        sender_name: sender.full_name(),
        text,
        modality: Modality::Text,
        voice: None,
    })
}

#[cfg(test)]
#[path = "mapping_tests.rs"]
mod tests;
