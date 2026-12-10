//! Spoken announcements nobody asked for just now, such as a reminder: a
//! chime, then the text, in a room the bot is in and someone listens to.

use super::hub::{VoiceHub, parse_voice_handle};
use super::room::Room;
use crate::domain::delivery::Announce;
use serenity::all::UserId;
use sintra_shared::{DomainError, Locale};
use std::num::NonZeroU64;
use std::sync::Arc;

impl VoiceHub {
    /// Speaks `text` with a chime in the room `target` names. Fails when the
    /// bot is no longer there or nobody is, so the caller can write instead.
    pub(crate) async fn announce(
        &self,
        target: Announce<'_>,
        text: &str,
    ) -> Result<(), DomainError> {
        let gone = || DomainError::unavailable("nobody to announce to in a voice channel");
        let (room, user) = match target {
            Announce::Room(handle) => {
                let target = parse_voice_handle(handle).ok_or_else(gone)?;
                let room = self
                    .room(target.guild)
                    .await
                    .filter(|r| r.channel == target.channel)
                    .ok_or_else(gone)?;
                (room, target.user)
            }
            Announce::User(user) => {
                let user: u64 = user.parse().map_err(|_| gone())?;
                (self.room_with(user).await.ok_or_else(gone)?, user)
            }
        };
        let live = self.live()?;
        if live.humans_in(room.guild, room.channel).is_empty() {
            return Err(gone());
        }
        room.chime().await;
        room.say(text, Locale::detect(text), Some(user)).await;
        Ok(())
    }

    /// The room `user` sits in, among the rooms the bot is in.
    async fn room_with(&self, user: u64) -> Option<Arc<Room>> {
        let user = UserId::from(NonZeroU64::new(user)?);
        let live = self.live().ok()?;
        let guild = live.locate(user, None)?.0;
        self.room(guild)
            .await
            .filter(|room| live.humans_in(room.guild, room.channel).contains(&user))
    }
}
