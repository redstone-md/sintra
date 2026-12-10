//! What the voice side needs besides the Discord connection.

use sintra_media::MusicCatalog;
use sintra_voice::{SpeechPort, VoiceRouter};
use std::sync::Arc;
use std::time::Duration;

/// Voice settings, read once when `sintra serve` starts.
pub struct VoiceSettings {
    /// The local speech engine, or the loopback stand-in.
    pub speech: Arc<dyn SpeechPort>,
    /// Listening modes, addressing and the fast path.
    pub router: VoiceRouter,
    /// Music sources in routing order.
    pub catalog: MusicCatalog,
    /// Highest volume a command can set, in percent.
    pub volume_ceiling: u8,
    /// How long the bot stays alone in a voice channel before leaving.
    pub idle_leave: Duration,
    /// Discord user ids whose voice channel the bot follows, usually the owner's.
    pub follow: Vec<u64>,
    /// The yt-dlp program played tracks are resolved with.
    pub ytdlp: &'static str,
}
