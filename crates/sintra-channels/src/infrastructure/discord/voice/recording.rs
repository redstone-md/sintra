//! Recordings at the hub: the notice for people joining a recorded room,
//! the list for `/record list`, and [`RecordingRooms`] for the dashboard.

use super::hub::VoiceHub;
use super::room::Room;
use async_trait::async_trait;
use serenity::all::{ChannelId, GuildId, UserId, VoiceState};
use sintra_recording::{Manifest, RecordingRooms, RoomView, StopReason};
use sintra_shared::{DomainError, ErrorKind};
use sintra_voice::{RecordingReport, VoiceCommand, VoiceReport};
use std::sync::Arc;

impl VoiceHub {
    /// Tells a person who just entered a recorded room about the recording.
    pub(super) async fn arrived(
        &self,
        old: Option<&VoiceState>,
        state: &VoiceState,
        (guild, channel): (GuildId, ChannelId),
    ) {
        let moved_in = old.and_then(|o| o.channel_id) != Some(channel);
        let bot = state.member.as_ref().is_some_and(|m| m.user.bot);
        if !moved_in || bot {
            return;
        }
        if let Some(room) = self.room(guild).await.filter(|r| r.channel == channel) {
            room.recording_arrival(state.user_id).await;
        }
    }

    /// Whether `user` may run `command` heard by `audience` people; see
    /// [`VoiceSettings::permits`](super::settings::VoiceSettings::permits).
    pub(crate) fn permits(&self, user: UserId, command: &VoiceCommand, audience: usize) -> bool {
        self.live()
            .is_ok_and(|live| self.inner.settings.permits(&live, user, command, audience))
    }

    /// Recent recordings, for `/record list` from anywhere.
    pub(super) fn recording_list(&self) -> VoiceReport {
        super::room::list_report(self.inner.settings.recording.as_ref())
    }

    /// The room `key` (`<guild>:<channel>`) names.
    async fn keyed(&self, key: &str) -> Result<Arc<Room>, DomainError> {
        let missing = || DomainError::new(ErrorKind::NotFound, "Sintra is not in that room");
        let (guild, channel) = key.split_once(':').ok_or_else(missing)?;
        let guild = guild
            .parse::<u64>()
            .ok()
            .filter(|g| *g != 0)
            .ok_or_else(missing)?;
        let channel = channel.parse::<u64>().map_err(|_| missing())?;
        self.room(GuildId::new(guild))
            .await
            .filter(|r| r.channel.get() == channel)
            .ok_or_else(missing)
    }
}

/// What a report that should have started or stopped something says.
fn refusal(report: VoiceReport) -> DomainError {
    DomainError::invalid(report.text(sintra_shared::Locale::En))
}

#[async_trait]
impl RecordingRooms for VoiceHub {
    async fn rooms(&self) -> Vec<RoomView> {
        let rooms: Vec<Arc<Room>> = self.inner.rooms.lock().await.values().cloned().collect();
        let live = self.live().ok();
        rooms
            .iter()
            .map(|room| {
                let names = live
                    .as_ref()
                    .and_then(|l| l.cache.guild(room.guild))
                    .map(|g| {
                        let channel = g.channels.get(&room.channel).map(|c| c.name.clone());
                        (g.name.clone(), channel)
                    });
                let (guild, channel) = names.unwrap_or_default();
                RoomView {
                    key: format!("{}:{}", room.guild, room.channel),
                    guild,
                    channel: channel.unwrap_or_else(|| room.channel.to_string()),
                    people: live
                        .as_ref()
                        .map_or(0, |l| l.humans_in(room.guild, room.channel).len()),
                    recording: room.recording_id(),
                }
            })
            .collect()
    }

    async fn start(&self, room: &str) -> Result<String, DomainError> {
        let room = self.keyed(room).await?;
        let report = room.start_recording(None).await?;
        room.recording_id().ok_or_else(|| refusal(report))
    }

    async fn stop(&self, room: &str) -> Result<Manifest, DomainError> {
        let room = self.keyed(room).await?;
        let id = room.recording_id();
        let report = room.stop_recording(StopReason::Requested).await?;
        let library = &self
            .inner
            .settings
            .recording
            .as_ref()
            .ok_or_else(|| refusal(report.clone()))?
            .library;
        id.ok_or_else(|| refusal(report))
            .and_then(|id| library.get(&id))
    }

    async fn play(&self, room: &str, id: &str, layer: Option<&str>) -> Result<String, DomainError> {
        let room = self.keyed(room).await?;
        match room.play_recording(Some(id), layer).await? {
            VoiceReport::Recording(RecordingReport::Playing(title)) => Ok(title),
            other => Err(refusal(other)),
        }
    }
}
