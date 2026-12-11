//! What is happening now, as typed events for the live feed. Events carry
//! stages, ids, names and durations, never what people said or the replies.

use crate::domain::trace::{Stage, TurnTrace};
use serde::Serialize;

/// Whether a stage began or ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// The stage began.
    Start,
    /// The stage ended; the event carries its duration.
    End,
}

/// One live event.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Activity {
    /// A turn moved through a stage.
    Stage {
        /// Turn id.
        turn: u64,
        /// Channel of the turn, such as `discord` or `dashboard`.
        channel: String,
        /// Whether the reply is spoken.
        voice: bool,
        /// The stage.
        stage: Stage,
        /// Provider and model of an LLM call, or the tool's name.
        #[serde(skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        /// Start or end.
        phase: Phase,
        /// Duration of an ended stage, in milliseconds.
        #[serde(skip_serializing_if = "Option::is_none")]
        ms: Option<u64>,
    },
    /// A turn finished; its waterfall.
    Turn {
        /// The trace of the turn.
        trace: TurnTrace,
    },
    /// A voice room opened or closed.
    Room {
        /// Room id.
        room: String,
        /// True when it opened.
        open: bool,
    },
    /// Someone started or stopped talking in a voice room.
    Speaking {
        /// Room id.
        room: String,
        /// Speaker's display name.
        speaker: String,
        /// True while talking.
        speaking: bool,
    },
    /// Music started or stopped in a voice room.
    Music {
        /// Room id.
        room: String,
        /// True while playing.
        playing: bool,
    },
    /// An LLM provider failed and the chain moved on.
    Fallback {
        /// Provider name.
        provider: String,
        /// Model id.
        model: String,
        /// Error kind, such as `rate_limited`.
        kind: String,
    },
    /// A background job fired: a watch check, timer, alarm or task.
    Job {
        /// What kind of job.
        kind: String,
    },
    /// A failure worth seeing as it happens.
    Error {
        /// Component, such as `speech` or `tool`.
        component: String,
        /// Error kind or short log-safe reason.
        kind: String,
    },
}

/// A turn in progress, for the live panel.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LiveTurn {
    /// Turn id.
    pub turn: u64,
    /// Channel of the turn.
    pub channel: String,
    /// Whether the reply is spoken.
    pub voice: bool,
    /// Current stage.
    pub stage: Stage,
    /// Provider and model, or tool name, of the current stage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// When the current stage began, unix milliseconds.
    pub since_ms: u64,
}

/// A voice room, for the live panel.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct LiveRoom {
    /// Room id.
    pub room: String,
    /// Names of the people talking now.
    pub speaking: Vec<String>,
    /// Whether music plays.
    pub music: bool,
}

/// Everything the live panel shows, sent when a client connects.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct LiveSnapshot {
    /// Turns in progress.
    pub turns: Vec<LiveTurn>,
    /// Open voice rooms.
    pub rooms: Vec<LiveRoom>,
    /// The latest finished turns, newest last.
    pub recent: Vec<TurnTrace>,
}
