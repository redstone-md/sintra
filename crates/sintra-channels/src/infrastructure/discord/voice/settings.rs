//! What the voice side needs besides the Discord connection.

use super::live::Live;
use serenity::all::UserId;
use sintra_media::MusicCatalog;
use sintra_recording::RecordingLibrary;
use sintra_voice::{
    ConversationPolicy, RecordAction, SoundBank, SpeechPort, VoiceCommand, VoiceMemory,
    VoicePreferences, VoiceRouter,
};
use std::sync::Arc;
use std::time::Duration;

/// Voice settings, read once when `sintra serve` starts.
pub struct VoiceSettings {
    /// The local speech engine, or the loopback stand-in.
    pub speech: Arc<dyn SpeechPort>,
    /// Listening modes, addressing and the fast path.
    pub router: VoiceRouter,
    /// Follow-ups, chat mode and barge-in.
    pub conversation: ConversationPolicy,
    /// Music sources in routing order.
    pub catalog: MusicCatalog,
    /// Highest volume a command can set, in percent.
    pub volume_ceiling: u8,
    /// How long the bot stays alone in a voice channel before leaving.
    pub idle_leave: Duration,
    /// Discord user ids whose voice channel the bot follows, usually the owner's.
    pub follow: Vec<u64>,
    /// Silence sent after a speaker's last packet so the engine sees the
    /// turn end: `[speech] end_of_turn_ms` plus a margin for the VAD window.
    pub silence_tail: Duration,
    /// The yt-dlp program played tracks are resolved with.
    pub ytdlp: &'static str,
    /// What a request naming nothing plays when the room has no earlier
    /// request to repeat; `None` asks the person instead.
    pub default_request: Option<String>,
    /// Where rooms are saved for a restart; `None` when `[voice] restore` is off.
    pub memory: Option<VoiceMemory>,
    /// The voices people and rooms chose.
    pub preferences: Arc<VoicePreferences>,
    /// Sound effects for expressive replies.
    pub sounds: Arc<SoundBank>,
    /// Recordings of rooms; `None` when `[recording] enabled` is off.
    pub recording: Option<RecordingSettings>,
}

/// `[recording]` as rooms use it.
pub struct RecordingSettings {
    /// The recordings folder.
    pub library: RecordingLibrary,
    /// Anyone in the room may stop a recording.
    pub anyone_can_stop: bool,
    /// Show 🔴 in Sintra's nickname while recording.
    pub nickname_indicator: bool,
}

impl VoiceSettings {
    /// What [`Self::silence_tail`] adds to the configured end-of-turn
    /// silence: Silero's window and speech padding need this much more.
    pub const TAIL_MARGIN: Duration = super::room::TAIL_MARGIN;

    /// Whether `user` may run `command` heard by `audience` people.
    /// Stopping a recording is open to everyone in the room when
    /// `[recording] anyone_can_stop` is on: a person who did not agree to
    /// be recorded must be able to end it.
    pub(crate) fn permits(
        &self,
        live: &Live,
        user: UserId,
        command: &VoiceCommand,
        audience: usize,
    ) -> bool {
        let open = matches!(command, VoiceCommand::Record(RecordAction::Stop))
            && self.recording.as_ref().is_some_and(|r| r.anyone_can_stop);
        open || live.permits(user, command.capability(), audience)
    }
}
