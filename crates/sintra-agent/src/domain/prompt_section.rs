//! A port for extra system-prompt text, such as the skills catalog.

use sintra_tools::ToolContext;

/// Adds a block to the system prompt of a turn. Sections are sent after the
/// fixed prompt as a separate system message, so the cached prefix stays the
/// same.
pub trait PromptSection: Send + Sync {
    /// The block for a turn of `ctx`, or `None` to add nothing.
    fn section(&self, ctx: &ToolContext) -> Option<String>;

    /// The block for a reply spoken in a voice room, added after
    /// [`section`](Self::section); `None` by default.
    fn spoken_section(&self, _ctx: &ToolContext) -> Option<String> {
        None
    }
}
