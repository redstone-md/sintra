//! Recording the room: starting and stopping, the notice everyone in the
//! room gets, and the 🔴 in Sintra's nickname while it runs.

use super::super::settings::RecordingSettings;
use super::{Requester, Room};
use serenity::all::{CreateAllowedMentions, CreateMessage, UserId};
use sintra_recording::{Manifest, Recorder, RecorderEvents, RoomInfo, StopReason};
use sintra_shared::{DomainError, Locale};
use sintra_voice::{RecordAction, RecordingNotice, RecordingReport, VoiceReport};
use std::collections::HashSet;
use std::sync::{Arc, Weak};

/// Discord's longest nickname.
const NICK_MAX: usize = 32;
/// Recordings `/record list` shows.
const LIST_LIMIT: usize = 10;

/// A recording running in the room.
pub(crate) struct Active {
    pub recorder: Recorder,
    /// Speakers whose layer was named.
    pub described: HashSet<u64>,
    /// The nickname to put back, when the indicator changed it.
    nickname: Option<Option<String>>,
}

/// Hands a recording that stopped by itself back to its room.
struct Ended {
    room: Weak<Room>,
    runtime: tokio::runtime::Handle,
}

impl RecorderEvents for Ended {
    fn ended(&self, id: &str, reason: StopReason, _manifest: Option<Manifest>) {
        let (room, id) = (self.room.clone(), id.to_owned());
        self.runtime.spawn(async move {
            if let Some(room) = room.upgrade() {
                room.recording_ended(&id, reason).await;
            }
        });
    }
}

/// Recent recordings, one line each, newest first.
pub(crate) fn list_report(settings: Option<&RecordingSettings>) -> VoiceReport {
    let Some(settings) = settings else {
        return report(RecordingReport::Disabled);
    };
    let lines = settings.library.list();
    let lines = lines.iter().take(LIST_LIMIT).enumerate();
    report(RecordingReport::List(
        lines.map(|(i, m)| list_line(i, m)).collect(),
    ))
}

/// One line of `/record list`: number, start, room, length and layers.
pub(crate) fn list_line(index: usize, manifest: &Manifest) -> String {
    let names: Vec<&str> = manifest.layers.iter().map(|l| l.label.as_str()).collect();
    let minutes = manifest.duration_ms.div_ceil(60_000);
    let when = super::replay::started(manifest);
    let room = &manifest.room.name;
    format!(
        "{}. {when} · {room} · {minutes} min · {}",
        index + 1,
        names.join(", ")
    )
}

fn report(report: RecordingReport) -> VoiceReport {
    VoiceReport::Recording(report)
}

impl Room {
    pub(super) fn recording(&self) -> std::sync::MutexGuard<'_, Option<Active>> {
        self.recording.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// The id of the recording running here.
    pub(crate) fn recording_id(&self) -> Option<String> {
        self.recording()
            .as_ref()
            .map(|a| a.recorder.id().to_owned())
    }

    /// Runs a recording command from someone in the room.
    pub(super) async fn record(
        &self,
        action: RecordAction,
        requester: &Requester,
    ) -> Result<VoiceReport, DomainError> {
        match action {
            RecordAction::Start => self.start_recording(Some(requester.user)).await,
            RecordAction::Stop => self.stop_recording(StopReason::Requested).await,
            RecordAction::List => Ok(list_report(self.settings.recording.as_ref())),
            RecordAction::Play { recording, layer } => {
                self.play_recording(recording.as_deref(), layer.as_deref())
                    .await
            }
        }
    }

    /// Starts recording and tells everyone in the room; `by` is the
    /// Discord user who asked, `None` for the dashboard.
    pub(crate) async fn start_recording(
        &self,
        by: Option<u64>,
    ) -> Result<VoiceReport, DomainError> {
        let Some(settings) = &self.settings.recording else {
            return Ok(report(RecordingReport::Disabled));
        };
        if self
            .recording()
            .as_ref()
            .is_some_and(|a| a.recorder.running())
        {
            return Ok(report(RecordingReport::AlreadyRecording));
        }
        let name = self
            .live
            .cache
            .guild(self.guild)
            .and_then(|g| g.channels.get(&self.channel).map(|c| c.name.clone()))
            .unwrap_or_else(|| self.channel.get().to_string());
        let room = RoomInfo {
            guild: self.guild.get().to_string(),
            channel: self.channel.get().to_string(),
            name,
        };
        let started_by = Some(by.map_or_else(
            || "dashboard".to_owned(),
            |user| self.live.display_name(self.guild, UserId::new(user)),
        ));
        let events = Arc::new(Ended {
            room: self.me.clone(),
            runtime: tokio::runtime::Handle::current(),
        });
        let recorder = settings.library.start(room, started_by, events)?;
        let mut described = HashSet::new();
        for user in self.live.humans_in(self.guild, self.channel) {
            recorder.describe(self.participant(user.get()));
            described.insert(user.get());
        }
        tracing::info!(guild = %self.guild, recording = %recorder.id(), "recording started");
        let nickname = if settings.nickname_indicator {
            self.mark_nickname().await
        } else {
            None
        };
        *self.recording() = Some(Active {
            recorder,
            described,
            nickname,
        });
        let anyone_can_stop = settings.anyone_can_stop;
        self.announce(RecordingNotice::Started { anyone_can_stop }, None)
            .await;
        Ok(report(RecordingReport::Started))
    }

    /// Stops the recording, if any, and tells the room.
    pub(crate) async fn stop_recording(
        &self,
        reason: StopReason,
    ) -> Result<VoiceReport, DomainError> {
        let Some(active) = self.recording().take() else {
            return Ok(report(RecordingReport::NotRecording));
        };
        let manifest = active.recorder.stop(reason).await;
        self.unmark_nickname(active.nickname).await;
        if reason != StopReason::RoomClosed {
            self.announce(RecordingNotice::Stopped, None).await;
        }
        let manifest = manifest?;
        Ok(report(RecordingReport::Stopped {
            seconds: manifest.duration_ms / 1000,
            layers: manifest.layers.len(),
        }))
    }

    /// The recording stopped by itself: a limit or a write error.
    async fn recording_ended(&self, id: &str, reason: StopReason) {
        let active = {
            let mut recording = self.recording();
            match recording.as_ref() {
                Some(active) if active.recorder.id() == id => recording.take(),
                _ => None,
            }
        };
        if let Some(active) = active {
            tracing::info!(guild = %self.guild, ?reason, "recording stopped by itself");
            self.unmark_nickname(active.nickname).await;
            self.announce(RecordingNotice::Limit, None).await;
        }
    }

    /// Tells `user`, who just joined, that the room is being recorded.
    pub(crate) async fn recording_arrival(&self, user: UserId) {
        if self.recording().is_some() {
            self.announce(RecordingNotice::Ongoing, Some(user)).await;
        }
    }

    /// Speaks `notice` in the room and posts it in the channel's chat,
    /// mentioning `to` when given. Recording people needs their notice;
    /// the chat line stays for those who did not hear it.
    async fn announce(&self, notice: RecordingNotice, to: Option<UserId>) {
        let locale = self.room_locale();
        let text = notice.text(locale);
        let mark = if matches!(notice, RecordingNotice::Stopped | RecordingNotice::Limit) {
            "⏹"
        } else {
            "🔴"
        };
        let line = match to {
            Some(user) => format!("{mark} <@{user}> {text}"),
            None => format!("{mark} {text}"),
        };
        let mentions = CreateAllowedMentions::new().users(to);
        let message = CreateMessage::new()
            .content(line)
            .allowed_mentions(mentions);
        if let Err(error) = self.channel.send_message(&self.live.http, message).await {
            tracing::info!(guild = %self.guild, %error, "cannot post the recording notice");
        }
        self.say(text, locale, None).await;
    }

    /// The language most people in the room set in `acl.toml`; English
    /// when none did.
    fn room_locale(&self) -> Locale {
        let humans = self.live.humans_in(self.guild, self.channel);
        let ru = humans
            .iter()
            .filter(|u| self.live.locale(**u) == Locale::Ru)
            .count();
        if ru * 2 > humans.len() {
            Locale::Ru
        } else {
            Locale::En
        }
    }

    /// Puts 🔴 before Sintra's name in the guild; the old nickname to put
    /// back, or `None` when Discord refused (no Change Nickname permission).
    async fn mark_nickname(&self) -> Option<Option<String>> {
        let me = self.live.cache.current_user().clone();
        let old = self
            .live
            .cache
            .guild(self.guild)
            .and_then(|g| g.members.get(&me.id).and_then(|m| m.nick.clone()));
        let base = old.clone().unwrap_or_else(|| me.name.clone());
        let marked: String = format!("🔴 {base}").chars().take(NICK_MAX).collect();
        match self
            .guild
            .edit_nickname(&self.live.http, Some(&marked))
            .await
        {
            Ok(()) => Some(old),
            Err(error) => {
                tracing::debug!(guild = %self.guild, %error, "cannot mark the nickname");
                None
            }
        }
    }

    async fn unmark_nickname(&self, old: Option<Option<String>>) {
        let Some(old) = old else {
            return;
        };
        if let Err(error) = self
            .guild
            .edit_nickname(&self.live.http, old.as_deref())
            .await
        {
            tracing::debug!(guild = %self.guild, %error, "cannot restore the nickname");
        }
    }
}
