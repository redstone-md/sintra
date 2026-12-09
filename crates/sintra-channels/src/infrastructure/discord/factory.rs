//! Builds Discord adapters for the channel supervisor.

use super::adapter::DiscordChannel;
use crate::domain::addressing::GroupAddressing;
use crate::domain::channel::Channel;
use crate::domain::factory::{ChannelFactory, ChannelSettings};
use sintra_shared::{ChannelId, DomainError};
use std::sync::Arc;

/// Channel id of the Discord adapter, matching `[channels.discord]`.
pub const DISCORD: &str = "discord";

/// Creates [`DiscordChannel`]s from `DISCORD_BOT_TOKEN`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DiscordFactory;

impl ChannelFactory for DiscordFactory {
    fn id(&self) -> &'static str {
        DISCORD
    }

    fn create(
        &self,
        token: &str,
        settings: &ChannelSettings,
    ) -> Result<Arc<dyn Channel>, DomainError> {
        // People often copy the token together with the header scheme.
        let token = token.strip_prefix("Bot ").unwrap_or(token);
        if !is_token_shaped(token) {
            return Err(DomainError::invalid(
                "DISCORD_BOT_TOKEN must be the bot token from the developer portal (three parts joined by dots)",
            ));
        }
        Ok(Arc::new(DiscordChannel::new(
            ChannelId::new(DISCORD),
            token.to_owned(),
            GroupAddressing::new(&settings.names),
        )?))
    }
}

/// Bot tokens are three base64url parts joined by dots; anything else would
/// only fail later with a less helpful error.
fn is_token_shaped(token: &str) -> bool {
    let parts: Vec<&str> = token.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
}

#[cfg(test)]
mod tests {
    use super::DiscordFactory;
    use crate::domain::factory::{ChannelFactory, ChannelSettings};

    #[test]
    fn rejects_a_malformed_token_without_echoing_it() {
        let settings = ChannelSettings::default();
        let error = DiscordFactory
            .create("not a token", &settings)
            .err()
            .expect("rejected");
        assert!(!error.message().contains("not a token"));
        assert!(DiscordFactory.create("MTIz.GhIj_k.a-b9", &settings).is_ok());
        assert!(DiscordFactory.create("Bot MTIz.GhIj.ab", &settings).is_ok());
    }
}
