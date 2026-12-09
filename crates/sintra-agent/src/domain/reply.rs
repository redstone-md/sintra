//! The result of one agent turn.

use serde::Serialize;
use sintra_llm::Usage;

/// How a tool call ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    /// The tool ran.
    Ok,
    /// The tool failed or does not exist.
    Error,
    /// The ACL forbids it for this principal.
    Denied,
    /// Allowed only after a confirmation this channel cannot ask for yet.
    NeedsConfirmation,
}

/// One tool call made during the turn.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Step {
    /// Tool name.
    pub tool: String,
    /// Arguments the model passed.
    pub arguments: serde_json::Value,
    /// What the model got back.
    pub output: String,
    /// Outcome.
    pub status: StepStatus,
}

/// The answer to one message.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AgentReply {
    /// Text for the person.
    pub reply: String,
    /// Provider of the final completion.
    pub provider: String,
    /// Model of the final completion.
    pub model: String,
    /// Tokens summed over every completion in the turn, when reported.
    pub usage: Option<Usage>,
    /// Tool calls in order.
    pub steps: Vec<Step>,
}
