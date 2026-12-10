//! The voice side of the Discord adapter: rooms per guild, kept across
//! adapter restarts, and the [`VoiceControl`] the tools and commands use.

use super::live::Live;
use super::room::Room;
use super::settings::VoiceSettings;
use async_trait::async_trait;
use serenity::all::{ChannelId, GuildId, UserId, VoiceState};
use sintra_shared::{DomainError, Locale, Origin};
use sintra_voice::{VoiceCommand, VoiceControl, VoiceReport};
use std::collections::HashMap;
use std::sync::{Arc, RwLock, Weak};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// How often a room checks whether it was left alone.
const IDLE_CHECK: Duration = Duration::from_secs(15);
/// Prefix of the reply handle that routes an agent reply to speech.
const VOICE_HANDLE: &str = "voice:";

/// The reply handle of a spoken turn in `guild` answering `user`.
pub(crate) fn voice_handle(guild: GuildId, user: u64) -> String {
    format!("{VOICE_HANDLE}{guild}:{user}")
}

/// The guild and user of a voice reply handle.
pub(crate) fn parse_voice_handle(handle: &str) -> Option<(GuildId, u64)> {
    let (guild, user) = handle.strip_prefix(VOICE_HANDLE)?.split_once(':')?;
    let guild = guild.parse::<std::num::NonZeroU64>().ok()?;
    Some((GuildId::from(guild), user.parse().ok()?))
}

/// Shared voice state. Cheap to clone.
#[derive(Clone)]
pub struct VoiceHub {
    inner: Arc<Inner>,
}

struct Inner {
    settings: Arc<VoiceSettings>,
    live: RwLock<Option<Live>>,
    rooms: Mutex<HashMap<GuildId, Arc<Room>>>,
}

fn say(locale: Locale, en: &str, ru: &str) -> DomainError {
    DomainError::invalid(if locale == Locale::Ru { ru } else { en })
}

impl VoiceHub {
    /// A hub with no Discord connection yet.
    pub fn new(settings: VoiceSettings) -> Self {
        Self {
            inner: Arc::new(Inner {
                settings: Arc::new(settings),
                live: RwLock::new(None),
                rooms: Mutex::default(),
            }),
        }
    }

    pub(crate) fn attach(&self, live: Live) {
        *self.inner.live.write().unwrap_or_else(|p| p.into_inner()) = Some(live);
    }

    /// Leaves every room and forgets the connection.
    pub(crate) async fn detach(&self) {
        let rooms: Vec<Arc<Room>> = self
            .inner
            .rooms
            .lock()
            .await
            .drain()
            .map(|(_, r)| r)
            .collect();
        for room in rooms {
            room.close().await;
        }
        *self.inner.live.write().unwrap_or_else(|p| p.into_inner()) = None;
    }

    fn live(&self) -> Result<Live, DomainError> {
        self.inner
            .live
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
            .ok_or_else(|| DomainError::unavailable("Discord is not connected"))
    }

    async fn room(&self, guild: GuildId) -> Option<Arc<Room>> {
        self.inner.rooms.lock().await.get(&guild).cloned()
    }

    /// Joins `channel`, moving from another channel of the guild if needed.
    pub(crate) async fn join(
        &self,
        guild: GuildId,
        channel: ChannelId,
    ) -> Result<Arc<Room>, DomainError> {
        if let Some(room) = self.room(guild).await.filter(|r| r.channel == channel) {
            return Ok(room);
        }
        self.leave(guild).await;
        let room = Room::open(self.live()?, self.inner.settings.clone(), guild, channel).await?;
        self.inner.rooms.lock().await.insert(guild, room.clone());
        self.watch_idle(guild, Arc::downgrade(&room));
        Ok(room)
    }

    /// Leaves the guild's voice channel; false when not in one.
    pub(crate) async fn leave(&self, guild: GuildId) -> bool {
        let room = self.inner.rooms.lock().await.remove(&guild);
        match room {
            Some(room) => {
                room.close().await;
                true
            }
            None => false,
        }
    }

    /// Speaks an agent reply in the guild's room.
    pub(crate) async fn speak(
        &self,
        guild: GuildId,
        user: u64,
        text: &str,
    ) -> Result<(), DomainError> {
        let room = self
            .room(guild)
            .await
            .ok_or_else(|| DomainError::unavailable("no longer in that voice channel"))?;
        room.say(text, Locale::detect(text), Some(user)).await;
        Ok(())
    }

    /// Follows the configured people between voice channels.
    pub(crate) async fn on_voice_state(&self, state: &VoiceState) {
        let (Some(guild), Some(channel)) = (state.guild_id, state.channel_id) else {
            return;
        };
        if !self.inner.settings.follow.contains(&state.user_id.get()) {
            return;
        }
        if let Err(error) = self.join(guild, channel).await {
            tracing::warn!(guild = %guild, error = %error.message(), "cannot follow into a voice channel");
        }
    }

    /// Leaves the room once nobody but bots has been in it for `idle_leave`.
    fn watch_idle(&self, guild: GuildId, room: Weak<Room>) {
        let hub = Arc::downgrade(&self.inner);
        let limit = self.inner.settings.idle_leave;
        tokio::spawn(async move {
            let mut alone_since: Option<Instant> = None;
            loop {
                tokio::time::sleep(IDLE_CHECK).await;
                let (Some(inner), Some(room)) = (hub.upgrade(), room.upgrade()) else {
                    return;
                };
                let hub = VoiceHub { inner };
                let alone = hub
                    .live()
                    .map(|l| l.humans_in(guild, room.channel).is_empty())
                    .unwrap_or(true);
                let since = if alone {
                    *alone_since.get_or_insert_with(Instant::now)
                } else {
                    alone_since = None;
                    continue;
                };
                if since.elapsed() >= limit {
                    tracing::info!(guild = %guild, "leaving: alone in the voice channel");
                    drop(room);
                    hub.leave(guild).await;
                    return;
                }
            }
        });
    }

    /// People in `user`'s voice channel, at least 1: the audience of a command.
    pub(crate) fn audience(&self, user: UserId) -> usize {
        self.live()
            .ok()
            .and_then(|live| {
                let (guild, channel) = live.locate(user, None)?;
                Some(live.humans_in(guild, channel).len())
            })
            .unwrap_or(1)
            .max(1)
    }

    /// The room of the guild where `user` is in voice, else the only room.
    async fn room_for(&self, live: &Live, user: UserId) -> Option<Arc<Room>> {
        if let Some((guild, _)) = live.locate(user, None)
            && let Some(room) = self.room(guild).await
        {
            return Some(room);
        }
        let rooms = self.inner.rooms.lock().await;
        (rooms.len() == 1)
            .then(|| rooms.values().next().cloned())
            .flatten()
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

#[cfg(test)]
mod tests {
    use super::{parse_voice_handle, voice_handle};
    use serenity::all::GuildId;

    #[test]
    fn voice_handles_round_trip() {
        let handle = voice_handle(GuildId::new(42), 7);
        assert_eq!(parse_voice_handle(&handle), Some((GuildId::new(42), 7)));
        assert_eq!(parse_voice_handle("123"), None);
    }
}
