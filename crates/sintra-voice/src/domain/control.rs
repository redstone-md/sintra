//! Voice and music commands, from speech, typed commands or LLM tools, and
//! the port the voice platform implements to run them.

use crate::domain::intent::{FastIntent, VolumeChange};
use crate::domain::report::VoiceReport;
use async_trait::async_trait;
use sintra_media::MusicQuery;
use sintra_shared::{DomainError, Origin};

/// Something to do in a voice room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceCommand {
    /// Join the requester's voice channel.
    Join,
    /// Leave the voice channel.
    Leave,
    /// Find and play or queue something.
    Play(MusicQuery),
    /// Pause the music.
    Pause,
    /// Resume the music.
    Resume,
    /// Stop the music and clear the queue.
    Stop,
    /// Skip to the next track.
    Skip,
    /// Say what is playing.
    NowPlaying,
    /// List the queue.
    Queue,
    /// Change the volume.
    Volume(VolumeChange),
}

impl From<FastIntent> for VoiceCommand {
    fn from(intent: FastIntent) -> Self {
        match intent {
            FastIntent::Play(query) => Self::Play(query),
            FastIntent::Pause => Self::Pause,
            FastIntent::Resume => Self::Resume,
            FastIntent::Stop => Self::Stop,
            FastIntent::Skip => Self::Skip,
            FastIntent::NowPlaying => Self::NowPlaying,
            FastIntent::Volume(change) => Self::Volume(change),
        }
    }
}

impl VoiceCommand {
    /// ACL capability the command needs; the same names as the LLM tools.
    pub fn capability(&self) -> &'static str {
        match self {
            Self::Join => "voice.join",
            Self::Leave => "voice.leave",
            Self::Play(_) => "music.play",
            Self::Pause => "music.pause",
            Self::Resume => "music.resume",
            Self::Stop => "music.stop",
            Self::Skip => "music.skip",
            Self::NowPlaying | Self::Queue => "music.queue",
            Self::Volume(_) => "music.volume",
        }
    }

    /// The command a typed `/name argument` stands for, or `None` for other
    /// names and a `/play` or `/volume` without a usable argument.
    pub fn from_typed(name: &str, argument: Option<&str>) -> Option<Self> {
        let argument = argument.map(str::trim).filter(|a| !a.is_empty());
        Some(match name {
            "join" => Self::Join,
            "leave" => Self::Leave,
            "play" => Self::Play(MusicQuery::new(argument?)),
            "pause" => Self::Pause,
            "resume" => Self::Resume,
            "stopmusic" => Self::Stop,
            "skip" => Self::Skip,
            "np" => Self::NowPlaying,
            "queue" => Self::Queue,
            "volume" => Self::Volume(volume(argument?)?),
            _ => return None,
        })
    }
}

/// `40` sets 40 %, `+10` and `-10` step, `mute` and `unmute` toggle.
pub fn volume(argument: &str) -> Option<VolumeChange> {
    let argument = argument.trim().trim_end_matches('%');
    match argument {
        "mute" => return Some(VolumeChange::Mute),
        "unmute" => return Some(VolumeChange::Unmute),
        _ => {}
    }
    if let Some(rest) = argument.strip_prefix('+') {
        return rest.parse().ok().map(|n| VolumeChange::by(1, n));
    }
    if let Some(rest) = argument.strip_prefix('-') {
        return rest.parse().ok().map(|n| VolumeChange::by(-1, n));
    }
    argument.parse().ok().map(VolumeChange::from_percent)
}

/// Runs voice commands where the requester is: implemented by the Discord
/// adapter. Fails with a message fit to show when the requester is in no
/// voice channel or nothing can be played.
#[async_trait]
pub trait VoiceControl: Send + Sync {
    /// Runs one command for the person behind `origin`.
    async fn execute(
        &self,
        origin: &Origin,
        command: VoiceCommand,
    ) -> Result<VoiceReport, DomainError>;
}

#[cfg(test)]
mod tests {
    use super::{VoiceCommand, volume};
    use crate::domain::intent::VolumeChange;
    use sintra_media::MusicQuery;

    #[test]
    fn typed_commands_and_volume_arguments() {
        assert_eq!(
            VoiceCommand::from_typed("play", Some(" lofi ")),
            Some(VoiceCommand::Play(MusicQuery::new("lofi")))
        );
        assert_eq!(VoiceCommand::from_typed("play", None), None);
        assert_eq!(VoiceCommand::from_typed("help", None), None);
        assert_eq!(volume("40"), Some(VolumeChange::Set(40)));
        assert_eq!(volume("+15"), Some(VolumeChange::Step(15)));
        assert_eq!(volume("-5%"), Some(VolumeChange::Step(-5)));
        assert_eq!(volume("loud"), None);
        assert_eq!(VoiceCommand::Queue.capability(), "music.queue");
    }
}
