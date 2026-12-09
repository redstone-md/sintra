//! Asks Telegram how many people are in a group.

use teloxide::Bot;
use teloxide::prelude::Requester;
use teloxide::types::ChatId;

/// People in `chat` besides the bot, or `None` when Telegram did not say.
pub(crate) async fn people(bot: &Bot, chat: ChatId) -> Option<usize> {
    match bot.get_chat_member_count(chat).await {
        Ok(total) => Some((total as usize).saturating_sub(1)),
        Err(error) => {
            tracing::debug!(error = %super::error::domain_error(&error), "member count unavailable");
            None
        }
    }
}
