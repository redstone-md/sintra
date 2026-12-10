//! Direct messages to a user who did not write first, such as a reminder.

use super::error::domain_error;
use serenity::all::{ChannelId, Http, UserId};
use sintra_shared::DomainError;
use std::num::NonZeroU64;

/// The DM channel with `user`, opened if needed. Discord returns the
/// existing one when there is one.
pub(super) async fn open(http: &Http, user: &str) -> Result<ChannelId, DomainError> {
    let user = user
        .parse::<NonZeroU64>()
        .map(UserId::from)
        .map_err(|_| DomainError::invalid("a Discord user id must be a snowflake"))?;
    user.create_dm_channel(http)
        .await
        .map(|channel| channel.id)
        .map_err(|e| domain_error(&e))
}
