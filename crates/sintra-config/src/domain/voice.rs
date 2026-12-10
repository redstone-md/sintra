//! Voice and music settings.

use serde::{Deserialize, Serialize};
use sintra_media::SourceKind;

/// When Sintra treats speech in a voice room as meant for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListenMode {
    /// After the wake word, detected by keyword spotting.
    Wake,
    /// When the name is spoken at the start or end of a phrase.
    Addressed,
    /// Every phrase, for one-to-one calls.
    Open,
}

/// The `[voice]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct VoiceConfig {
    /// Active listening modes; any of them can trigger.
    #[serde(default = "default_listen")]
    pub listen: Vec<ListenMode>,
    /// Spellings of the assistant's name for addressing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<String>,
    /// Highest volume a command can set, in percent.
    #[serde(default = "default_ceiling")]
    pub volume_ceiling: u8,
    /// Use a loopback stand-in instead of `sintra-speech` (`[speech]`): it
    /// logs audio and answers synthesis with a tone, for trying Discord
    /// voice before the models are installed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub speech_loopback: bool,
    /// After a restart, rejoin the voice channels the bot was in and bring
    /// back their music queue and volume.
    #[serde(default = "default_restore")]
    pub restore: bool,
    /// State saved longer ago than this many minutes is not restored.
    #[serde(default = "default_restore_max_age")]
    pub restore_max_age_minutes: u32,
}

impl VoiceConfig {
    /// Longest allowed [`Self::restore_max_age_minutes`]: one week.
    pub const MAX_RESTORE_AGE_MINUTES: u32 = 7 * 24 * 60;
}

fn default_restore() -> bool {
    true
}

fn default_restore_max_age() -> u32 {
    6 * 60
}

fn default_listen() -> Vec<ListenMode> {
    vec![ListenMode::Wake, ListenMode::Addressed]
}

fn default_ceiling() -> u8 {
    100
}

impl Default for VoiceConfig {
    fn default() -> Self {
        Self {
            listen: default_listen(),
            names: Vec::new(),
            volume_ceiling: default_ceiling(),
            speech_loopback: false,
            restore: default_restore(),
            restore_max_age_minutes: default_restore_max_age(),
        }
    }
}

/// The `[music]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MusicConfig {
    /// Enabled sources. Spotify must be listed explicitly; it is off by default.
    #[serde(default = "default_sources")]
    pub sources: Vec<SourceKind>,
    /// The yt-dlp program for YouTube, SoundCloud and links: a name on
    /// `PATH` or a full path.
    #[serde(default = "default_ytdlp")]
    pub ytdlp: String,
    /// What a request that names nothing ("включи музыку", "play something")
    /// plays when there is no earlier request to repeat, such as `"lofi"`.
    /// Unset: the assistant asks what to play.
    #[serde(default)]
    pub default_request: Option<String>,
}

fn default_ytdlp() -> String {
    "yt-dlp".to_owned()
}

fn default_sources() -> Vec<SourceKind> {
    vec![
        SourceKind::Radio,
        SourceKind::SoundCloud,
        SourceKind::YouTube,
        SourceKind::Local,
    ]
}

impl Default for MusicConfig {
    fn default() -> Self {
        Self {
            sources: default_sources(),
            ytdlp: default_ytdlp(),
            default_request: None,
        }
    }
}
