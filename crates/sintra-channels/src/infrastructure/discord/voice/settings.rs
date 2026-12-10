//! What the voice side needs besides the Discord connection.

use sintra_media::MusicCatalog;
use sintra_voice::{
    ConversationPolicy, SoundBank, SpeechPort, VoiceMemory, VoicePreferences, VoiceRouter,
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
}

impl VoiceSettings {
    /// What [`Self::silence_tail`] adds to the configured end-of-turn
    /// silence: Silero's window and speech padding need this much more.
    pub const TAIL_MARGIN: Duration = super::room::TAIL_MARGIN;
}
