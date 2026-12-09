//! Remembers how many people are in each group, so a reply's audience is known
//! without asking Telegram on every message.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use teloxide::Bot;
use teloxide::prelude::Requester;
use teloxide::types::ChatId;

/// How long a member count is trusted.
const FRESH_FOR: Duration = Duration::from_secs(600);

/// Cached member counts of groups, the bot itself excluded.
#[derive(Default)]
pub(crate) struct MemberCounts {
    known: Mutex<HashMap<ChatId, (Option<usize>, Instant)>>,
}

impl MemberCounts {
    /// People in `chat` besides the bot, or `None` when Telegram did not say.
    pub(crate) async fn people(&self, bot: &Bot, chat: ChatId) -> Option<usize> {
        if let Some((count, at)) = self.lock().get(&chat)
            && at.elapsed() < FRESH_FOR
        {
            return *count;
        }
        let count = match bot.get_chat_member_count(chat).await {
            Ok(total) => Some((total as usize).saturating_sub(1)),
            Err(error) => {
                tracing::debug!(error = %super::error::domain_error(&error), "member count unavailable");
                None
            }
        };
        self.lock().insert(chat, (count, Instant::now()));
        count
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<ChatId, (Option<usize>, Instant)>> {
        self.known
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
