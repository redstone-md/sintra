//! Music and voice-room tools: `music.play`, `music.stop`, `music.volume`,
//! `music.queue` and the rest, `voice.join` and `voice.leave`, and the voice
//! choice tools of `voice_choice.rs`. They act in
//! the caller's Discord voice channel through a [`VoiceControl`].

use super::voice_choice;
use crate::application::registry::ToolRegistry;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_media::MusicQuery;
use sintra_shared::{DomainError, Locale};
use sintra_voice::domain::control::volume;
use sintra_voice::{VoiceCommand, VoiceControl};
use std::sync::Arc;

/// Which command a tool runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Play,
    Stop,
    Pause,
    Resume,
    Skip,
    Volume,
    Queue,
    Join,
    Leave,
}

const ALL: [Kind; 9] = [
    Kind::Play,
    Kind::Stop,
    Kind::Pause,
    Kind::Resume,
    Kind::Skip,
    Kind::Volume,
    Kind::Queue,
    Kind::Join,
    Kind::Leave,
];

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Play => "music.play",
            Self::Stop => "music.stop",
            Self::Pause => "music.pause",
            Self::Resume => "music.resume",
            Self::Skip => "music.skip",
            Self::Volume => "music.volume",
            Self::Queue => "music.queue",
            Self::Join => "voice.join",
            Self::Leave => "voice.leave",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Play => {
                "Play music in the caller's Discord voice channel: a genre or mood (internet radio), an artist or track (SoundCloud, YouTube) or a link, Spotify links included. Returns at once: the search runs in the background and the user gets a notice when the track starts or is not found, so call it once per request. Artist and track names can look like anything (numbers, slang, drug words such as \"9 грамм\"): pass them verbatim, never refuse or reword them."
            }
            Self::Stop => "Stop the music and clear the queue.",
            Self::Pause => "Pause the music.",
            Self::Resume => "Resume paused music.",
            Self::Skip => "Skip to the next track in the queue.",
            Self::Volume => {
                "Change the music volume: a level such as \"40\", a step such as \"+10\" or \"-10\", or \"mute\" / \"unmute\"."
            }
            Self::Queue => "List what is playing and what is queued.",
            Self::Join => "Join the caller's Discord voice channel.",
            Self::Leave => "Leave the voice channel.",
        }
    }

    fn parameters(self) -> Value {
        let argument = |name: &str, description: &str| {
            json!({
                "type": "object",
                "properties": { name: { "type": "string", "description": description } },
                "required": [name],
                "additionalProperties": false
            })
        };
        match self {
            Self::Play => argument(
                "query",
                "What to play, exactly in the user's words, or a URL",
            ),
            Self::Volume => argument("level", "40, +10, -10, mute or unmute"),
            _ => json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        }
    }

    fn command(self, args: &Value) -> Result<VoiceCommand, DomainError> {
        let text = |key: &str| {
            args.get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| DomainError::invalid(format!("{key} is required")))
        };
        Ok(match self {
            Self::Play => VoiceCommand::Play(MusicQuery::new(text("query")?)),
            Self::Stop => VoiceCommand::Stop,
            Self::Pause => VoiceCommand::Pause,
            Self::Resume => VoiceCommand::Resume,
            Self::Skip => VoiceCommand::Skip,
            Self::Volume => VoiceCommand::Volume(
                volume(text("level")?)
                    .ok_or_else(|| DomainError::invalid("unknown volume level"))?,
            ),
            Self::Queue => VoiceCommand::Queue,
            Self::Join => VoiceCommand::Join,
            Self::Leave => VoiceCommand::Leave,
        })
    }
}

/// One voice or music tool.
struct VoiceTool {
    kind: Kind,
    control: Arc<dyn VoiceControl>,
}

#[async_trait]
impl Tool for VoiceTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: self.kind.name().into(),
            description: self.kind.description().into(),
            parameters: self.kind.parameters(),
        }
    }

    fn capability(&self) -> &str {
        self.kind.name()
    }

    fn risk(&self) -> Risk {
        match self.kind {
            Kind::Queue => Risk::Read,
            _ => Risk::Act,
        }
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let origin = ctx.origin.as_ref().ok_or_else(|| {
            DomainError::invalid("voice tools work only from a Discord chat or voice channel")
        })?;
        let report = self
            .control
            .execute(origin, self.kind.command(&args)?)
            .await?;
        Ok(ToolOutput {
            // English for the model; it answers in the user's language.
            content: report.text(Locale::En),
            // Titles come from radio directories and video sites.
            tainted: matches!(self.kind, Kind::Play | Kind::Queue | Kind::Skip),
        })
    }
}

/// Registers every music and voice tool over `control`.
pub fn register_voice(registry: &mut ToolRegistry, control: Arc<dyn VoiceControl>) {
    for kind in ALL {
        registry.register(Arc::new(VoiceTool {
            kind,
            control: control.clone(),
        }));
    }
    for kind in voice_choice::Kind::ALL {
        registry.register(Arc::new(voice_choice::VoiceChoiceTool {
            kind,
            control: control.clone(),
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::Kind;
    use serde_json::json;
    use sintra_voice::{VoiceCommand, VolumeChange};

    #[test]
    fn arguments_become_commands() {
        assert_eq!(
            Kind::Volume.command(&json!({"level": "+10"})).unwrap(),
            VoiceCommand::Volume(VolumeChange::Step(10))
        );
        assert!(Kind::Play.command(&json!({"query": "  "})).is_err());
        assert_eq!(
            Kind::Leave.command(&json!({})).unwrap(),
            VoiceCommand::Leave
        );
    }
}
