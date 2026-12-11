//! The waterfall of one turn: its stages with their offsets and durations.

use serde::Serialize;

/// A stage of a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Silence after the last word until the speech engine ends the turn.
    Endpoint,
    /// The final transcript: end of the turn to the text.
    Stt,
    /// Waiting behind other turns of the conversation or the turn limit.
    Queue,
    /// Looking up memory and other per-turn context for the prompt.
    Context,
    /// One LLM call; its mark is the first token.
    Llm,
    /// One tool call.
    Tool,
    /// First reply text to its first synthesized audio.
    Synthesis,
    /// The reply playing in the voice room.
    Playback,
    /// The whole turn.
    Turn,
}

/// One stage of a finished turn.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Span {
    /// The stage.
    pub stage: Stage,
    /// Provider and model, or tool name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Start, milliseconds after the turn's origin.
    pub start_ms: u64,
    /// Duration in milliseconds.
    pub ms: u64,
    /// A point inside the span, such as an LLM call's first token,
    /// milliseconds after the span's start.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mark_ms: Option<u64>,
}

/// A finished turn.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TurnTrace {
    /// Turn id.
    pub turn: u64,
    /// Channel of the turn.
    pub channel: String,
    /// Whether the reply was spoken.
    pub voice: bool,
    /// The origin: the end of speech for a voice turn, else the arrival of
    /// the message; unix milliseconds.
    pub started_ms: u64,
    /// Origin to the end of the last stage, in milliseconds.
    pub total_ms: u64,
    /// The stages in start order.
    pub spans: Vec<Span>,
}

impl TurnTrace {
    /// For a voice turn, the end of speech to the first reply audio: the
    /// delay the speaker feels.
    pub fn first_audio_ms(&self) -> Option<u64> {
        self.spans
            .iter()
            .find(|s| s.stage == Stage::Playback)
            .map(|s| s.start_ms)
    }
}
