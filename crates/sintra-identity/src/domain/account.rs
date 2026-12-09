//! A platform account as written in `acl.toml`: `<channel>:<id>`.

use crate::domain::error::PolicyError;
use sintra_shared::ChannelId;

/// A user id on one channel, such as `telegram:123456789`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Account {
    channel: ChannelId,
    user: String,
}

impl Account {
    /// An account from a channel and the platform user id the channel reports.
    pub fn new(channel: ChannelId, user: impl Into<String>) -> Self {
        Self {
            channel,
            user: user.into(),
        }
    }

    /// Parses `<channel>:<id>`; both parts must be non-empty. The id may hold
    /// further colons, because some platforms use them in ids.
    pub fn parse(raw: &str) -> Result<Self, PolicyError> {
        let invalid = |reason| PolicyError::Account {
            account: raw.to_owned(),
            reason,
        };
        let (channel, user) = raw
            .split_once(':')
            .ok_or_else(|| invalid("expected <channel>:<id>"))?;
        if channel.trim().is_empty() || user.trim().is_empty() {
            return Err(invalid("channel and id must not be empty"));
        }
        if channel != channel.trim() || user != user.trim() {
            return Err(invalid("remove the spaces around the channel and id"));
        }
        Ok(Self::new(ChannelId::new(channel), user))
    }

    /// The channel.
    pub fn channel(&self) -> &ChannelId {
        &self.channel
    }

    /// The platform user id.
    pub fn user(&self) -> &str {
        &self.user
    }
}
