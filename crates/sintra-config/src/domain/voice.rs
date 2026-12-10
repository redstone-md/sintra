//! Voice and music settings.

use serde::{Deserialize, Serialize};
use sintra_media::SourceKind;
use std::path::{Path, PathBuf};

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

/// Who may go on talking without the name after a reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FollowUpScope {
    /// Only the person answered.
    #[default]
    Speaker,
    /// Anyone listed in the room.
    Room,
}

/// Whose voice over a spoken reply stops it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BargeInScope {
    /// Only the person being answered.
    Answered,
    /// Anyone listed in the room.
    #[default]
    Anyone,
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
    #[serde(default = "default_true")]
    pub restore: bool,
    /// State saved longer ago than this many minutes is not restored.
    #[serde(default = "default_restore_max_age")]
    pub restore_max_age_minutes: u32,
    /// Seconds after a reply during which the conversation goes on without
    /// the name; 0 turns follow-ups off.
    #[serde(default = "default_follow_up")]
    pub follow_up_seconds: u32,
    /// Who the follow-up window is open to.
    #[serde(default)]
    pub follow_up_scope: FollowUpScope,
    /// Minutes of silence after which chat mode ends.
    #[serde(default = "default_chat_idle")]
    pub chat_idle_minutes: u32,
    /// Whose voice over a reply stops it.
    #[serde(default)]
    pub barge_in_scope: BargeInScope,
    /// Milliseconds of talking over a reply that stop it.
    #[serde(default = "default_barge_in_ms")]
    pub barge_in_ms: u32,
    /// Teach the agent tags for mood, volume and pauses in spoken replies.
    #[serde(default = "default_true")]
    pub expressive: bool,
    /// Teach it the sound tags as well.
    #[serde(default = "default_true")]
    pub expressive_sounds: bool,
    /// The soundpad directory: audio files and `soundpad.toml`, relative to
    /// the configuration file. Unset: `$XDG_DATA_HOME/sintra/sounds`, else
    /// `~/.local/share/sintra/sounds`. `sounds_dir`, its old name, still works.
    #[serde(default, alias = "sounds_dir", skip_serializing_if = "Option::is_none")]
    pub soundpad_dir: Option<PathBuf>,
    /// Longest a soundpad sound plays, in seconds; longer files are cut.
    #[serde(default = "default_soundpad_seconds")]
    pub soundpad_max_seconds: u32,
}

impl VoiceConfig {
    /// The soundpad directory: [`Self::soundpad_dir`] beside `config_path`,
    /// else `sintra/sounds` in the user's data directory, else `sounds`
    /// beside the configuration.
    pub fn soundpad_path(&self, config_path: &Path) -> PathBuf {
        let base = config_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        if let Some(dir) = &self.soundpad_dir {
            return base.join(dir);
        }
        let data = std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
        match data {
            Some(dir) => dir.join("sintra/sounds"),
            None => base.join("sounds"),
        }
    }

    /// Allowed [`Self::soundpad_max_seconds`].
    pub const SOUNDPAD_SECONDS: std::ops::RangeInclusive<u32> = 1..=30;

    /// Longest allowed [`Self::restore_max_age_minutes`]: one week.
    pub const MAX_RESTORE_AGE_MINUTES: u32 = 7 * 24 * 60;
    /// Allowed [`Self::follow_up_seconds`].
    pub const FOLLOW_UP_SECONDS: std::ops::RangeInclusive<u32> = 0..=60;
    /// Allowed [`Self::chat_idle_minutes`].
    pub const CHAT_IDLE_MINUTES: std::ops::RangeInclusive<u32> = 1..=60;
    /// Allowed [`Self::barge_in_ms`].
    pub const BARGE_IN_MS: std::ops::RangeInclusive<u32> = 100..=2000;

    /// Checks the conversation keys.
    pub fn validate_conversation(&self) -> Result<(), String> {
        let checks = [
            (
                "follow_up_seconds",
                self.follow_up_seconds,
                Self::FOLLOW_UP_SECONDS,
            ),
            (
                "chat_idle_minutes",
                self.chat_idle_minutes,
                Self::CHAT_IDLE_MINUTES,
            ),
            ("barge_in_ms", self.barge_in_ms, Self::BARGE_IN_MS),
            (
                "soundpad_max_seconds",
                self.soundpad_max_seconds,
                Self::SOUNDPAD_SECONDS,
            ),
        ];
        for (key, value, range) in checks {
            if !range.contains(&value) {
                return Err(format!(
                    "voice.{key} must be {} to {}",
                    range.start(),
                    range.end()
                ));
            }
        }
        Ok(())
    }
}

fn default_soundpad_seconds() -> u32 {
    10
}

fn default_follow_up() -> u32 {
    8
}

fn default_chat_idle() -> u32 {
    3
}

fn default_barge_in_ms() -> u32 {
    300
}

fn default_true() -> bool {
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
            restore: true,
            restore_max_age_minutes: default_restore_max_age(),
            follow_up_seconds: default_follow_up(),
            follow_up_scope: FollowUpScope::default(),
            chat_idle_minutes: default_chat_idle(),
            barge_in_scope: BargeInScope::default(),
            barge_in_ms: default_barge_in_ms(),
            expressive: true,
            expressive_sounds: true,
            soundpad_dir: None,
            soundpad_max_seconds: default_soundpad_seconds(),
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

#[cfg(test)]
mod tests {
    use super::VoiceConfig;
    use std::path::Path;

    /// Configurations written before the soundpad keep their sounds folder.
    #[test]
    fn the_old_sounds_dir_key_names_the_soundpad() {
        let voice: VoiceConfig = toml::from_str("sounds_dir = \"memes\"").unwrap();
        let config = Path::new("/etc/sintra/sintra.toml");
        assert_eq!(voice.soundpad_path(config), Path::new("/etc/sintra/memes"));
        assert_eq!(voice.soundpad_max_seconds, 10);
    }
}
