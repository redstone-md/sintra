//! Per-turn prompt blocks: gathering them, and the memory's block.

use crate::domain::turn_context::TurnContext;
use async_trait::async_trait;
use sintra_memory::MemoryPrompt;
use sintra_tools::ToolContext;
use std::sync::Arc;

/// The blocks of every source that has one for this turn, joined.
pub(crate) async fn gather(
    sources: &[Arc<dyn TurnContext>],
    ctx: &ToolContext,
    message: &str,
) -> Option<String> {
    let mut blocks = Vec::new();
    for source in sources {
        if let Some(block) = source.context(ctx, message).await {
            blocks.push(block);
        }
    }
    (!blocks.is_empty()).then(|| blocks.join("\n\n"))
}

/// The speaker's persona settings, profile and facts. `ctx.principal` is
/// the person who sent this message, also in a group or a voice room, so
/// only their own memory is read.
#[async_trait]
impl TurnContext for MemoryPrompt {
    async fn context(&self, ctx: &ToolContext, message: &str) -> Option<String> {
        self.block(&ctx.principal.id, ctx.audience, message).await
    }
}
