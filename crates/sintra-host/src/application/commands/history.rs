//! A conversation's history around a turn: a background summary swapped in
//! when it is loaded, and the next one started after it is saved.

use super::CommandService;
use sintra_agent::HistoryError;
use sintra_llm::{Message, ProviderChain};
use sintra_tools::ToolContext;
use std::sync::Arc;

impl CommandService {
    /// The history of `key` for a turn, with a background summary swapped
    /// in when one is ready and the quick commands since the last turn added.
    pub async fn load_history(&self, key: &str) -> Result<Vec<Message>, HistoryError> {
        let mut history = self.history.history(key).await?;
        if self.agent.take_ready_summary(key, &mut history) {
            tracing::debug!(%key, "using a background summary");
        }
        history.extend(self.quick.take(key));
        Ok(history)
    }

    /// Saves the history of `key` after a turn of `ctx` on `chain`, then
    /// starts summarizing it in the background when it grew past the soft
    /// budget. Never waits for the summary.
    pub async fn save_history(
        &self,
        key: &str,
        ctx: &ToolContext,
        chain: Arc<ProviderChain>,
        history: Vec<Message>,
    ) -> Result<(), HistoryError> {
        self.history.save(key, history.clone()).await?;
        self.agent.compact_later(key, chain, ctx, &history);
        Ok(())
    }
}
