//! The agent's side of a conversation's history between turns: summaries
//! made in the background and the window of the answering model.

use crate::application::agent::Agent;
use crate::application::prompt::system_prompt;
use crate::domain::budget::ModelLimitsSource;
use sintra_llm::{Message, ProviderChain};
use sintra_tools::ToolContext;
use std::sync::Arc;
use tokio::task::JoinHandle;

impl Agent {
    /// Sizes each turn's history from the context window of the model about
    /// to answer, as `limits` knows it.
    pub fn with_model_limits(mut self, limits: Arc<dyn ModelLimitsSource>) -> Self {
        self.context.set_limits(limits);
        self
    }

    /// Swaps a background summary of conversation `key` into `history` when
    /// one is ready. Call it after loading the history for a turn; it never
    /// waits for a summary still being written.
    pub fn take_ready_summary(&self, key: &str, history: &mut Vec<Message>) -> bool {
        self.context.take_ready(key, history)
    }

    /// After a turn of `key` in `ctx` was saved: when `history` is over the
    /// soft budget, summarizes its older messages in the background for
    /// [`take_ready_summary`](Self::take_ready_summary). Returns at once;
    /// the task is returned for tests.
    pub fn compact_later(
        &self,
        key: &str,
        chain: Arc<ProviderChain>,
        ctx: &ToolContext,
        history: &[Message],
    ) -> Option<JoinHandle<()>> {
        let system = system_prompt(&self.sections, ctx, false);
        let tools = self.runner.tools().visible_specs(ctx);
        let budget = self.context.budget(&chain, &system, &tools);
        self.context.after_turn(key, chain, history, &budget)
    }

    /// Forgets a waiting summary of `key`, after its history was cleared.
    pub fn forget(&self, key: &str) {
        self.context.forget(key);
    }
}
