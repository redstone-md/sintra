//! Plain text messages: the conversation they go to, a direct message when it
//! names a user, and replies that ping nobody.

use super::error::domain_error;
use crate::domain::delivery::direct_user;
use crate::domain::split::{DISCORD_MAX_CHARS, split_message};
use serenity::all::{CreateAllowedMentions, CreateMessage, Http};
use sintra_shared::{ConversationId, DomainError};
use std::num::NonZeroU64;

/// Sends `text` to `conversation` in parts Discord accepts; a `user:<id>`
/// conversation opens a direct message with that user.
pub(super) async fn send_text(
    http: &Http,
    conversation: &ConversationId,
    text: &str,
) -> Result<(), DomainError> {
    let channel = match direct_user(conversation) {
        Some(user) => super::direct::open(http, user).await?,
        None => channel_id(conversation)?,
    };
    for part in split_message(text, DISCORD_MAX_CHARS) {
        channel
            .send_message(http, reply(part))
            .await
            .map_err(|e| domain_error(&e))?;
    }
    Ok(())
}

/// A reply that pings nobody: the text comes from the model, which a guest or
/// injected content can steer into `@everyone` or role mentions.
fn reply(text: String) -> CreateMessage {
    CreateMessage::new()
        .content(text)
        .allowed_mentions(CreateAllowedMentions::new())
}

/// Discord channel id of a conversation; ids are non-zero 64-bit snowflakes.
pub(super) fn channel_id(
    conversation: &ConversationId,
) -> Result<serenity::all::ChannelId, DomainError> {
    conversation
        .as_str()
        .parse::<NonZeroU64>()
        .map(serenity::all::ChannelId::from)
        .map_err(|_| DomainError::invalid("a Discord conversation id must be a snowflake"))
}

#[cfg(test)]
mod tests {
    use super::reply;

    #[test]
    fn a_reply_parses_no_mentions() {
        let message = serde_json::to_value(reply("@everyone <@&1> <@2>".to_owned())).unwrap();
        assert_eq!(message["allowed_mentions"]["parse"], serde_json::json!([]));
    }
}
