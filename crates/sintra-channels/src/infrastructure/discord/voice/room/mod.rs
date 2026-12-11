//! One voice channel the bot is in: receive, music, speech and turns.

mod chime;
mod events;
mod expressive;
mod health;
mod inputs;
mod latency;
mod memory;
mod music;
mod pipe;
mod receive;
mod recording;
mod replay;
mod requests;
mod sounds;
mod speakers;
mod speech_queue;
mod ssrcs;
mod stream;
mod talk;
mod taps;
mod tts;
mod turns;
mod voices;
mod watch;

use super::live::Live;
use super::settings::VoiceSettings;
use memory::RoomMemory;
use music::Mix;
use serenity::all::{ChannelId, GuildId};
use sintra_shared::DomainError;
use sintra_voice::domain::speech::CoreToSpeech;
use sintra_voice::{VoiceCommand, VoiceReport};
use songbird::{Call, CoreEvent, Event};
use speakers::Speakers;
use speech_queue::Tts;
use std::sync::{Arc, Mutex, Weak};
use talk::Talk;
use tokio::task::JoinHandle;
use watch::Watch;

pub(crate) use recording::list_report;
pub(crate) use requests::{Reply, Requester};
pub(crate) use speakers::TAIL_MARGIN;

/// A joined voice channel.
pub(crate) struct Room {
    pub guild: GuildId,
    pub channel: ChannelId,
    call: Arc<tokio::sync::Mutex<Call>>,
    live: Live,
    settings: Arc<VoiceSettings>,
    mix: Mutex<Mix>,
    memory: RoomMemory,
    tts: Mutex<Tts>,
    speakers: Mutex<Speakers>,
    /// Who Sintra talks with, and the reply under way.
    talk: Mutex<Talk>,
    /// Play requests whose search has not finished.
    requests: requests::Requests,
    watch: Mutex<Watch>,
    /// The recording running here.
    recording: Mutex<Option<recording::Active>>,
    tasks: Mutex<Vec<JoinHandle<()>>>,
    /// A handle to itself for songbird event handlers.
    me: Weak<Room>,
}

impl Room {
    /// Joins `channel` and starts listening.
    ///
    /// The receive handlers are registered before joining: Discord announces
    /// each speaker's SSRC (voice gateway op 5) only once, right after the
    /// connection comes up for people already talking, and an announcement
    /// fired before the handlers exist is lost for the life of the room.
    pub async fn open(
        live: Live,
        settings: Arc<VoiceSettings>,
        guild: GuildId,
        channel: ChannelId,
    ) -> Result<Arc<Self>, DomainError> {
        let call = live.songbird.get_or_insert(guild);
        let level = settings.volume_ceiling.min(Mix::DEFAULT_LEVEL);
        let policy = settings.conversation;
        let room = Arc::new_cyclic(|me: &Weak<Room>| {
            let (requests, player) = requests::requests(me.clone());
            Self {
                guild,
                channel,
                call: call.clone(),
                live,
                settings,
                mix: Mutex::new(Mix::new(level)),
                memory: RoomMemory::default(),
                tts: Mutex::default(),
                speakers: Mutex::default(),
                talk: Mutex::new(Talk::new(policy)),
                requests,
                watch: Mutex::default(),
                recording: Mutex::default(),
                tasks: Mutex::new(vec![player]),
                me: me.clone(),
            }
        });
        {
            let mut call = call.lock().await;
            // Joining again in the same guild keeps old handlers; start clean.
            call.remove_all_global_events();
            for event in [
                CoreEvent::SpeakingStateUpdate,
                CoreEvent::VoiceTick,
                CoreEvent::ClientDisconnect,
                CoreEvent::DriverConnect,
                CoreEvent::DriverReconnect,
            ] {
                call.add_global_event(Event::Core(event), receive::Receiver::new(&room));
            }
        }
        if let Err(error) = room.live.songbird.join(guild, channel).await {
            if let Err(gone) = room.live.songbird.remove(guild).await {
                tracing::debug!(guild = %guild, error = %gone, "no voice connection to drop");
            }
            return Err(DomainError::unavailable(format!(
                "cannot join the voice channel: {error}"
            )));
        }
        let events = events::spawn(Arc::downgrade(&room), room.settings.speech.subscribe());
        let health = health::spawn(Arc::downgrade(&room));
        room.lock_tasks().extend([events, health]);
        tracing::info!(guild = %guild, channel = %channel, "joined a voice channel");
        metrics::gauge!("voice.rooms").increment(1.0);
        sintra_metrics::emit(sintra_metrics::Activity::Room {
            room: room.feed_id(),
            open: true,
        });
        Ok(room)
    }

    /// Stops everything and leaves the channel.
    pub async fn close(&self) {
        // First, so tracks ending below do not save an emptied room.
        self.memory.close();
        let _ = self
            .stop_recording(sintra_recording::StopReason::RoomClosed)
            .await;
        self.requests.clear();
        for task in self.lock_tasks().drain(..) {
            task.abort();
        }
        self.stop_speaking().await;
        let streams = self.speakers().drain_streams();
        for stream in streams {
            let _ = self
                .settings
                .speech
                .send(CoreToSpeech::Close { stream })
                .await;
        }
        if let Err(error) = self.live.songbird.remove(self.guild).await {
            tracing::debug!(guild = %self.guild, %error, "voice connection already gone");
        }
        tracing::info!(guild = %self.guild, "left the voice channel");
        metrics::gauge!("voice.rooms").decrement(1.0);
        sintra_metrics::emit(sintra_metrics::Activity::Room {
            room: self.feed_id(),
            open: false,
        });
    }

    /// Runs a command other than join and leave, which the hub handles.
    /// `requester` hears how a play request ends.
    pub async fn execute(
        &self,
        command: VoiceCommand,
        requester: Requester,
    ) -> Result<VoiceReport, DomainError> {
        let changes = !matches!(
            command,
            VoiceCommand::NowPlaying
                | VoiceCommand::Queue
                | VoiceCommand::Join
                | VoiceCommand::Leave
                | VoiceCommand::Voice { .. }
                | VoiceCommand::Voices
                | VoiceCommand::Sound { .. }
                | VoiceCommand::Sounds
                | VoiceCommand::Record(_)
        );
        let report = match command {
            VoiceCommand::Play(query) => self.play(query, requester).await,
            VoiceCommand::Pause => self.pause().await,
            VoiceCommand::Resume => self.resume().await,
            VoiceCommand::Stop => self.stop().await,
            VoiceCommand::Skip => self.skip().await,
            VoiceCommand::NowPlaying => Ok(VoiceReport::NowPlaying(self.now_playing().await)),
            VoiceCommand::Queue => Ok(self.queue_report().await),
            VoiceCommand::Volume(change) => Ok(self.change_volume(change).await),
            VoiceCommand::Join => Ok(VoiceReport::Joined),
            VoiceCommand::Leave => Ok(VoiceReport::Left),
            VoiceCommand::Voice { change, room } => {
                self.change_voice(&change, room, &requester).await
            }
            VoiceCommand::Voices => Ok(self.settings.preferences.list(requester.locale)),
            VoiceCommand::Sound { name, over } => Ok(self.play_sound(&name, over).await),
            VoiceCommand::Sounds => Ok(VoiceReport::Sounds(self.settings.sounds.names())),
            VoiceCommand::Record(action) => self.record(action, &requester).await,
        };
        if changes {
            self.remember().await;
        }
        report
    }

    /// People in the channel besides bots: the audience of anything said here.
    pub fn audience(&self) -> usize {
        self.live.humans_in(self.guild, self.channel).len().max(1)
    }

    fn lock_tasks(&self) -> std::sync::MutexGuard<'_, Vec<JoinHandle<()>>> {
        self.tasks.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn speakers(&self) -> std::sync::MutexGuard<'_, Speakers> {
        self.speakers.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn watch(&self) -> std::sync::MutexGuard<'_, Watch> {
        self.watch.lock().unwrap_or_else(|p| p.into_inner())
    }
}
