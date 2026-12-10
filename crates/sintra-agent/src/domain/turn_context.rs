//! A port for per-turn system-prompt text that depends on who is speaking
//! and what they said, such as the speaker's remembered facts.

use async_trait::async_trait;
use sintra_tools::ToolContext;

/// Adds a block to the system prompt of one turn. Unlike a fixed prompt
/// section it is asynchronous and sees the message, so it can look things
/// up. The block is sent as its own system message after the fixed prompt,
/// so the cached prefix stays the same, and it is never saved to history.
#[async_trait]
pub trait TurnContext: Send + Sync {
    /// The block for the turn of `ctx` answering `message`, or `None`.
    async fn context(&self, ctx: &ToolContext, message: &str) -> Option<String>;
}
