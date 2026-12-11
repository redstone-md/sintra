//! [`VoiceControl`] for the hub: where a command runs for the person asking,
//! and the ACL check against the audience of that very channel.

use super::hub::VoiceHub;
use super::live::Live;
use super::room::{Reply, Requester, Room};
use super::settings::VoiceSettings;
use async_trait::async_trait;
use serenity::all::{ChannelId, GuildId, UserId};
use sintra_shared::{DomainError, ErrorKind, Locale, Origin};
use sintra_voice::{RecordAction, VoiceCommand, VoiceControl, VoicePreferences, VoiceReport};
use std::sync::Arc;

fn say(locale: Locale, en: &str, ru: &str) -> DomainError {
    DomainError::invalid(if locale == Locale::Ru { ru } else { en })
}

/// Whether a command from someone at `caller` may run in a room at `room`:
/// only in the very channel they are in, never in another guild's or
/// channel's room, whose audience the ACL check did not see.
fn same_channel(caller: Option<(GuildId, ChannelId)>, room: (GuildId, ChannelId)) -> bool {
    caller == Some(room)
}

impl VoiceHub {
    /// The room of the voice channel `user` is in, if the bot is there too.
    async fn room_for(&self, live: &Live, user: UserId) -> Option<Arc<Room>> {
        let caller = live.locate(user, None);
        let (guild, _) = caller?;
        self.room(guild)
            .await
            .filter(|room| same_channel(caller, (room.guild, room.channel)))
    }
}

/// Fails unless `user` may run `command` heard by everyone in `channel`.
fn check(
    settings: &VoiceSettings,
    live: &Live,
    user: UserId,
    command: &VoiceCommand,
    (guild, channel): (GuildId, ChannelId),
    locale: Locale,
) -> Result<(), DomainError> {
    let audience = live.humans_in(guild, channel).len().max(1);
    let allowed = settings.permits(live, user, command, audience);
    permit(allowed, command, locale)
}

/// Fails unless `user` may run a command that affects only themselves.
fn check_alone(
    live: &Live,
    user: UserId,
    command: &VoiceCommand,
    locale: Locale,
) -> Result<(), DomainError> {
    permit(live.permits(user, command.capability(), 1), command, locale)
}

fn permit(allowed: bool, command: &VoiceCommand, locale: Locale) -> Result<(), DomainError> {
    if allowed {
        return Ok(());
    }
    tracing::info!(
        capability = command.capability(),
        "voice command denied by acl.toml"
    );
    let text = if locale == Locale::Ru {
        "Нет доступа."
    } else {
        "Not allowed."
    };
    Err(DomainError::new(ErrorKind::Forbidden, text))
}

/// Who asked and where to tell them how a request ends: spoken when the
/// request came from the room itself (a spoken agent turn, whose
/// conversation is the voice channel), else posted in the text conversation
/// it was typed in.
fn requester(origin: &Origin, user: UserId, locale: Locale, room: &Room) -> Requester {
    let typed_in = origin
        .conversation
        .as_str()
        .parse::<std::num::NonZeroU64>()
        .ok()
        .map(ChannelId::from)
        .filter(|channel| *channel != room.channel);
    Requester {
        user: user.get(),
        locale,
        reply: typed_in.map_or(Reply::Speak, Reply::Text),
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
                "I'm not in your voice channel.",
                "Я не в вашем голосовом канале.",
            )
        };
        // A person's own voice and the list need no voice channel: they
        // change only what the person hears.
        match &command {
            VoiceCommand::Voice {
                change,
                room: false,
            } => {
                check_alone(&live, user, &command, locale)?;
                let key = VoicePreferences::person_key(live.channel.as_str(), &user.to_string());
                return self.preferences().change(&key, locale, change).await;
            }
            VoiceCommand::Voices => {
                check_alone(&live, user, &command, locale)?;
                return Ok(self.preferences().list(locale));
            }
            VoiceCommand::Sounds => {
                check_alone(&live, user, &command, locale)?;
                return Ok(VoiceReport::Sounds(self.sounds().names()));
            }
            VoiceCommand::Record(RecordAction::List) => {
                check_alone(&live, user, &command, locale)?;
                return Ok(self.recording_list());
            }
            _ => {}
        }
        // Every command acts on the caller's own voice channel, so its
        // audience is what the ACL is checked against, whatever audience
        // the text conversation the command came from had.
        let here = live.locate(user, None).ok_or_else(not_in_voice)?;
        check(&self.inner.settings, &live, user, &command, here, locale)?;
        match command {
            VoiceCommand::Join => {
                self.join(here.0, here.1).await?;
                Ok(VoiceReport::Joined)
            }
            VoiceCommand::Leave => {
                let room = self.room_for(&live, user).await.ok_or_else(not_joined)?;
                self.leave(room.guild).await;
                Ok(VoiceReport::Left)
            }
            command @ (VoiceCommand::Play(_)
            | VoiceCommand::Sound { .. }
            | VoiceCommand::Record(RecordAction::Start)) => {
                let room = match self.room_for(&live, user).await {
                    Some(room) => room,
                    None => self.join(here.0, here.1).await?,
                };
                let requester = requester(origin, user, locale, &room);
                room.execute(command, requester).await
            }
            other => {
                let room = self.room_for(&live, user).await.ok_or_else(not_joined)?;
                let requester = requester(origin, user, locale, &room);
                room.execute(other, requester).await
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::same_channel;
    use serenity::all::{ChannelId, GuildId};

    #[test]
    fn commands_run_only_in_the_callers_own_channel() {
        let room = (GuildId::new(1), ChannelId::new(10));
        assert!(same_channel(Some(room), room));
        // Same guild, another channel; another guild; not in voice at all.
        assert!(!same_channel(
            Some((GuildId::new(1), ChannelId::new(11))),
            room
        ));
        assert!(!same_channel(
            Some((GuildId::new(2), ChannelId::new(10))),
            room
        ));
        assert!(!same_channel(None, room));
    }
}
