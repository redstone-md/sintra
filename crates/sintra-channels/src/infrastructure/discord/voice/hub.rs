//! The voice side of the Discord adapter: rooms per guild, kept across
//! adapter restarts. Commands run through its `VoiceControl` (`control.rs`).

use super::live::Live;
use super::room::Room;
use super::settings::VoiceSettings;
use serenity::all::{ChannelId, GuildId, UserId, VoiceState};
use sintra_shared::{DomainError, Locale};
use sintra_voice::VoiceMemory;
use std::collections::HashMap;
use std::sync::{Arc, RwLock, Weak};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// How often a room checks whether it was left alone.
const IDLE_CHECK: Duration = Duration::from_secs(15);
/// Prefix of the reply handle that routes an agent reply to speech.
const VOICE_HANDLE: &str = "voice:";

/// Where a spoken reply goes: the voice channel the turn was heard in and
/// the person it answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct VoiceTarget {
    pub guild: GuildId,
    pub channel: ChannelId,
    pub user: u64,
}

/// The reply handle of a spoken turn in `channel` answering `user`. The
/// channel is part of it so a reply is never read out in another channel
/// the bot moved to during the turn, to an audience the ACL did not check.
pub(crate) fn voice_handle(guild: GuildId, channel: ChannelId, user: u64) -> String {
    format!("{VOICE_HANDLE}{guild}:{channel}:{user}")
}

/// The target of a voice reply handle.
pub(crate) fn parse_voice_handle(handle: &str) -> Option<VoiceTarget> {
    let mut parts = handle.strip_prefix(VOICE_HANDLE)?.split(':');
    let guild = parts.next()?.parse::<std::num::NonZeroU64>().ok()?;
    let channel = parts.next()?.parse::<std::num::NonZeroU64>().ok()?;
    let user = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(VoiceTarget {
        guild: GuildId::from(guild),
        channel: ChannelId::from(channel),
        user,
    })
}

/// Shared voice state. Cheap to clone.
#[derive(Clone)]
pub struct VoiceHub {
    pub(super) inner: Arc<Inner>,
}

pub(super) struct Inner {
    pub(super) settings: Arc<VoiceSettings>,
    live: RwLock<Option<Live>>,
    pub(super) rooms: Mutex<HashMap<GuildId, Arc<Room>>>,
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

    /// Takes the running adapter's connection and starts the speech engine
    /// if this process supervises it and it is not running yet.
    pub(crate) fn attach(&self, live: Live) {
        self.inner.settings.speech.start();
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

    pub(super) fn live(&self) -> Result<Live, DomainError> {
        self.inner
            .live
            .read()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
            .ok_or_else(|| DomainError::unavailable("Discord is not connected"))
    }

    /// Where rooms are saved, when `[voice] restore` is on.
    pub(super) fn memory(&self) -> Option<&VoiceMemory> {
        self.inner.settings.memory.as_ref()
    }

    /// The voices people and rooms chose.
    pub(super) fn preferences(&self) -> &sintra_voice::VoicePreferences {
        &self.inner.settings.preferences
    }

    /// The sounds rooms play.
    pub(super) fn sounds(&self) -> &sintra_voice::SoundBank {
        &self.inner.settings.sounds
    }

    pub(super) async fn room(&self, guild: GuildId) -> Option<Arc<Room>> {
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
        room.remember().await;
        Ok(room)
    }

    /// Leaves the guild's voice channel on purpose, so a restart does not
    /// bring the bot back; false when not in one. Shutting down goes
    /// through [`Self::detach`] instead and keeps the saved room.
    pub(crate) async fn leave(&self, guild: GuildId) -> bool {
        let room = self.inner.rooms.lock().await.remove(&guild);
        match room {
            Some(room) => {
                room.close().await;
                if let Some(memory) = self.memory() {
                    memory.forget(guild.get());
                }
                true
            }
            None => false,
        }
    }

    /// Speaks an agent reply in the room it was asked in, if the bot is
    /// still there.
    pub(crate) async fn speak(&self, target: VoiceTarget, text: &str) -> Result<(), DomainError> {
        let room = self
            .room(target.guild)
            .await
            .filter(|r| r.channel == target.channel)
            .ok_or_else(|| DomainError::unavailable("no longer in that voice channel"))?;
        room.say(text, Locale::detect(text), Some(target.user))
            .await;
        Ok(())
    }

    /// The stream an agent reply to `target` is spoken from while it is
    /// written; `None` when the bot is no longer in that channel.
    pub(crate) async fn reply_stream(
        &self,
        target: VoiceTarget,
        cancel: tokio_util::sync::CancellationToken,
    ) -> Option<Arc<dyn crate::ReplyStream>> {
        let room = self
            .room(target.guild)
            .await
            .filter(|r| r.channel == target.channel)?;
        Some(Arc::new(room.open_reply(target.user, cancel)))
    }

    /// Follows the configured people between voice channels, and forgets a
    /// room the bot was removed from (kicked or the channel deleted).
    pub(crate) async fn on_voice_state(&self, old: Option<&VoiceState>, state: &VoiceState) {
        if let Ok(live) = self.live()
            && state.user_id == live.cache.current_user().id
        {
            if let (Some(guild), None) = (state.guild_id, state.channel_id) {
                // Only the room this update is about: after a move the old
                // channel's departure arrives once the new room exists.
                let left = old.and_then(|o| o.channel_id);
                if self
                    .room(guild)
                    .await
                    .is_some_and(|r| Some(r.channel) == left)
                {
                    tracing::info!(guild = %guild, "removed from the voice channel");
                    self.leave(guild).await;
                }
            }
            return;
        }
        let (Some(guild), Some(channel)) = (state.guild_id, state.channel_id) else {
            return;
        };
        self.arrived(old, state, (guild, channel)).await;
        if !self.inner.settings.follow.contains(&state.user_id.get()) {
            return;
        }
        if let Err(error) = self.join(guild, channel).await {
            tracing::warn!(guild = %guild, error = %error.message(), "cannot follow into a voice channel");
        }
    }

    /// Leaves the room once nobody but bots has been in it for `idle_leave`,
    /// and saves it on every check while people listen.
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
                    // Keeps the saved playback position recent.
                    room.remember().await;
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

    /// The play request a chat message addressed to the assistant makes,
    /// read by the voice fast-path grammar.
    pub(crate) fn typed_play(&self, text: &str) -> Option<sintra_media::MusicQuery> {
        self.inner.settings.router.typed_play(text)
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
}

#[cfg(test)]
mod tests {
    use super::{VoiceTarget, parse_voice_handle, voice_handle};
    use serenity::all::{ChannelId, GuildId};

    #[test]
    fn voice_handles_round_trip_with_the_channel() {
        let handle = voice_handle(GuildId::new(42), ChannelId::new(9), 7);
        let target = VoiceTarget {
            guild: GuildId::new(42),
            channel: ChannelId::new(9),
            user: 7,
        };
        assert_eq!(parse_voice_handle(&handle), Some(target));
        assert_eq!(parse_voice_handle("voice:42:7"), None);
        assert_eq!(parse_voice_handle("123"), None);
    }
}
