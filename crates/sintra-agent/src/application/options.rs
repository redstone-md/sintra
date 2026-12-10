//! Limits of one turn and of the history it carries.

use crate::domain::budget::ContextOptions;

/// Limits of one turn and of the history it carries.
#[derive(Debug, Clone, Copy)]
pub struct AgentOptions {
    /// Completions with tool calls before the model must answer in text.
    pub max_tool_rounds: usize,
    /// Longest tool output passed back to the model, in characters.
    pub max_tool_output: usize,
    /// How much history a turn carries and when it is summarized.
    pub context: ContextOptions,
    /// Latest messages a summary leaves word for word.
    pub summary_keep_messages: usize,
}

impl Default for AgentOptions {
    fn default() -> Self {
        Self {
            max_tool_rounds: 6,
            max_tool_output: 8_000,
            context: ContextOptions::default(),
            summary_keep_messages: 10,
        }
    }
}
