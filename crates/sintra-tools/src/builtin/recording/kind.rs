//! The four recording tools: their names, descriptions and argument schemas.

use serde_json::{Value, json};

/// Which recording tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Start,
    Stop,
    List,
    Play,
}

impl Kind {
    pub(super) const ALL: [Self; 4] = [Self::Start, Self::Stop, Self::List, Self::Play];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Start => "recording.start",
            Self::Stop => "recording.stop",
            Self::List => "recording.list",
            Self::Play => "recording.play",
        }
    }

    pub(super) fn description(self) -> &'static str {
        match self {
            Self::Start => {
                "Start recording the caller's Discord voice channel: each person, Sintra, music and sounds as separate layers plus a mix. Everyone in the channel is told aloud and in its chat. Only when the user asks for a recording."
            }
            Self::Stop => "Stop the recording of the caller's Discord voice channel.",
            Self::List => {
                "List recent recordings, newest first: number, start time, room, length and who is on it."
            }
            Self::Play => {
                "Play a recording back into the caller's voice channel: the mix, or one layer by speaker name or layer id. recording is a number from recording.list (1 is the newest) or an id; omitted, the newest."
            }
        }
    }

    pub(super) fn parameters(self) -> Value {
        match self {
            Self::Play => json!({
                "type": "object",
                "properties": {
                    "recording": { "type": "string", "description": "Number from recording.list or an id; the newest when omitted" },
                    "layer": { "type": "string", "description": "A speaker's name, a layer id (sintra, music, effects) or mix (default)" }
                },
                "additionalProperties": false
            }),
            _ => json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        }
    }
}
