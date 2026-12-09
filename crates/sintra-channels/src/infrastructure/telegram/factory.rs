//! Builds Telegram adapters for the channel supervisor.

use super::adapter::TelegramChannel;
use super::offset::UpdateOffsets;
use crate::domain::addressing::GroupAddressing;
use crate::domain::channel::Channel;
use crate::domain::factory::{ChannelFactory, ChannelSettings};
use sintra_shared::{ChannelId, DomainError};
use std::sync::Arc;
use teloxide::Bot;

/// Channel id of the Telegram adapter, matching `[channels.telegram]`.
pub const TELEGRAM: &str = "telegram";

/// Creates [`TelegramChannel`]s from `TELEGRAM_BOT_TOKEN`. Adapters for the
/// same bot share the polling offset, so a restart resumes where the last stopped.
#[derive(Debug, Default, Clone)]
pub struct TelegramFactory {
    offsets: UpdateOffsets,
}

impl ChannelFactory for TelegramFactory {
    fn id(&self) -> &'static str {
        TELEGRAM
    }

    fn create(
        &self,
        token: &str,
        settings: &ChannelSettings,
    ) -> Result<Arc<dyn Channel>, DomainError> {
        if !is_token_shaped(token) {
            return Err(DomainError::invalid(
                "TELEGRAM_BOT_TOKEN must look like <bot id>:<secret>, as BotFather issues it",
            ));
        }
        // Shaped as `<bot id>:<secret>`, checked above; update ids belong to the bot.
        let bot = token.split_once(':').map_or(token, |(id, _)| id);
        Ok(Arc::new(TelegramChannel::new(
            ChannelId::new(TELEGRAM),
            Bot::new(token),
            GroupAddressing::new(&settings.names),
            self.offsets.for_bot(bot),
        )))
    }
}

/// BotFather tokens are `<numeric bot id>:<secret>`; anything else would only
/// fail later with a less helpful error.
fn is_token_shaped(token: &str) -> bool {
    token.split_once(':').is_some_and(|(id, secret)| {
        !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_digit())
            && !secret.is_empty()
            && secret
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    })
}

#[cfg(test)]
mod tests {
    use super::TelegramFactory;
    use crate::domain::factory::{ChannelFactory, ChannelSettings};

    #[test]
    fn rejects_a_malformed_token_without_echoing_it() {
        let settings = ChannelSettings::default();
        let factory = TelegramFactory::default();
        let error = factory
            .create("not a token", &settings)
            .err()
            .expect("rejected");
        assert!(!error.message().contains("not a token"));
        assert!(factory.create("123456:AAE-x_y9", &settings).is_ok());
    }
}
