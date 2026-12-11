//! What a turn produces and where conversations are kept.

pub mod budget;
pub mod conversation_state;
pub mod error;
pub mod events;
pub mod history;
pub mod prompt_section;
pub mod reply;
pub mod spoken;
pub mod turn_context;

/// Longest message a person may send to the agent, in characters.
pub const MAX_MESSAGE_CHARS: usize = 4_000;
