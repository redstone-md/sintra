//! `voice.set_voice`, `voice.set_room_voice` and `voice.list_voices`: which
//! voice and speaking rate Sintra uses for the caller or their voice room.

use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::{DomainError, Locale};
use sintra_voice::{VoiceChange, VoiceCommand, VoiceControl};
use std::sync::Arc;

/// Which command a tool runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Set,
    SetRoom,
    List,
}

impl Kind {
    pub(super) const ALL: [Kind; 3] = [Kind::Set, Kind::SetRoom, Kind::List];

    fn name(self) -> &'static str {
        match self {
            Self::Set => "voice.set_voice",
            Self::SetRoom => "voice.set_room_voice",
            Self::List => "voice.list_voices",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Set => {
                "Change the voice or speaking rate Sintra uses when it speaks to the caller, in every voice room. Kept until changed."
            }
            Self::SetRoom => {
                "Change the voice or speaking rate for everyone in the caller's voice channel; a person's own choice still wins."
            }
            Self::List => "List the voices of the caller's language and which are installed.",
        }
    }

    fn parameters(self) -> Value {
        match self {
            Self::List => {
                json!({ "type": "object", "properties": {}, "additionalProperties": false })
            }
            Self::Set | Self::SetRoom => json!({
                "type": "object",
                "properties": { "voice": {
                    "type": "string",
                    "description": "A speaker name such as Irina, Dmitri or Amy, a catalog name such as piper-ru-irina, or female, male, faster, slower, normal or reset"
                } },
                "required": ["voice"],
                "additionalProperties": false
            }),
        }
    }

    fn command(self, args: &Value) -> Result<VoiceCommand, DomainError> {
        if self == Self::List {
            return Ok(VoiceCommand::Voices);
        }
        let argument = args.get("voice").and_then(Value::as_str).unwrap_or("");
        let change = VoiceChange::from_argument(argument).ok_or_else(|| {
            DomainError::invalid(format!(
                "unknown voice {argument:?}; call voice.list_voices to see the choices"
            ))
        })?;
        Ok(VoiceCommand::Voice {
            change,
            room: self == Self::SetRoom,
        })
    }
}

/// One voice-choice tool.
pub(super) struct VoiceChoiceTool {
    pub(super) kind: Kind,
    pub(super) control: Arc<dyn VoiceControl>,
}

#[async_trait]
impl Tool for VoiceChoiceTool {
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
            Kind::List => Risk::Read,
            Kind::Set | Kind::SetRoom => Risk::Act,
        }
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let origin = ctx.origin.as_ref().ok_or_else(|| {
            DomainError::invalid("voices can be chosen only from a Discord chat or voice channel")
        })?;
        let report = self
            .control
            .execute(origin, self.kind.command(&args)?)
            .await?;
        Ok(ToolOutput {
            // English for the model; it answers in the user's language.
            content: report.text(Locale::En),
            tainted: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Kind;
    use serde_json::json;
    use sintra_voice::{VoiceChange, VoiceCommand, VoiceWish};

    #[test]
    fn arguments_name_voices_genders_and_speeds() {
        assert_eq!(
            Kind::Set.command(&json!({"voice": "Irina"})).unwrap(),
            VoiceCommand::Voice {
                change: VoiceChange::Use(VoiceWish::Named("piper-ru-irina".into())),
                room: false
            }
        );
        assert_eq!(
            Kind::SetRoom.command(&json!({"voice": "faster"})).unwrap(),
            VoiceCommand::Voice {
                change: VoiceChange::Faster,
                room: true
            }
        );
        assert!(
            Kind::Set
                .command(&json!({"voice": "Morgan Freeman"}))
                .is_err()
        );
    }
}
