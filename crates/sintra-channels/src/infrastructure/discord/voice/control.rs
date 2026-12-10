//! [`VoiceControl`] for the hub: where a command runs for the person asking.

use super::hub::VoiceHub;
use super::live::Live;
use super::room::Room;
use async_trait::async_trait;
use serenity::all::UserId;
use sintra_shared::{DomainError, Locale, Origin};
use sintra_voice::{VoiceCommand, VoiceControl, VoiceReport};
use std::sync::Arc;

fn say(locale: Locale, en: &str, ru: &str) -> DomainError {
    DomainError::invalid(if locale == Locale::Ru { ru } else { en })
}

impl VoiceHub {
    /// The room of the guild where `user` is in voice, else the only room.
    async fn room_for(&self, live: &Live, user: UserId) -> Option<Arc<Room>> {
        if let Some((guild, _)) = live.locate(user, None)
            && let Some(room) = self.room(guild).await
        {
            return Some(room);
        }
        self.only_room().await
    }
}

#[async_trait]
impl VoiceControl for VoiceHub {
    async fn execute(
        &self,
        origin: &Origin,
        command: VoiceCommand,
    ) -> Result<VoiceReport, DomainError> {
        let live = self.live()?;
        if origin.channel != live.channel {
            return Err(DomainError::invalid(
                "voice commands work only from Discord",
            ));
        }
        let user = origin
            .sender
            .parse::<std::num::NonZeroU64>()
            .map(UserId::from)
            .map_err(|_| DomainError::invalid("not a Discord user id"))?;
        let locale = live.locale(user);
        let not_in_voice = || {
            say(
                locale,
                "Join a voice channel first.",
                "Сначала зайдите в голосовой канал.",
            )
        };
        let not_joined = || {
            say(
                locale,
                "I'm not in a voice channel.",
                "Я не в голосовом канале.",
            )
        };
        match command {
            VoiceCommand::Join => {
                let (guild, channel) = live.locate(user, None).ok_or_else(not_in_voice)?;
                self.join(guild, channel).await?;
                Ok(VoiceReport::Joined)
            }
            VoiceCommand::Leave => {
                let room = self.room_for(&live, user).await.ok_or_else(not_joined)?;
                self.leave(room.guild).await;
                Ok(VoiceReport::Left)
            }
            VoiceCommand::Play(query) => {
                let room = match self.room_for(&live, user).await {
                    Some(room) => room,
                    None => {
                        let (guild, channel) = live.locate(user, None).ok_or_else(not_in_voice)?;
                        self.join(guild, channel).await?
                    }
                };
                room.execute(VoiceCommand::Play(query)).await
            }
            other => {
                self.room_for(&live, user)
                    .await
                    .ok_or_else(not_joined)?
                    .execute(other)
                    .await
            }
        }
    }
}
