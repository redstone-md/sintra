//! Per-turn prompt blocks: gathering them, the memory's block and the
//! shared context of other conversations.

use crate::domain::turn_context::TurnContext;
use async_trait::async_trait;
use sintra_memory::{Here, Listener, MemoryPrompt, SharedContext};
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

/// The conversation a turn of `ctx` belongs to: its channel conversation,
/// or the dashboard, whose turns, like the CLI's, carry no origin.
fn here(ctx: &ToolContext) -> Here {
    match &ctx.origin {
        Some(origin) => Here::Conversation(format!("{}:{}", origin.channel, origin.conversation)),
        None => Here::Namespace(DASHBOARD.to_owned()),
    }
}

/// History namespace of the dashboard's sessions.
const DASHBOARD: &str = "dashboard";

/// The speaker's recent messages in their other conversations.
#[async_trait]
impl TurnContext for SharedContext {
    async fn context(&self, ctx: &ToolContext, _message: &str) -> Option<String> {
        let here = here(ctx);
        self.block(&Listener {
            person: &ctx.principal.id,
            owner: ctx.principal.is_owner(),
            here: &here,
            audience: ctx.audience,
        })
        .await
    }
}
