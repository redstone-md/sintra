//! Keeps each conversation's history within the answering model's window:
//! the budget, the summary before a turn as a last resort, and the
//! background summary after one.

use crate::application::background::BackgroundCompaction;
use crate::application::compaction::Compactor;
use crate::domain::budget::{ContextOptions, HistoryBudget, ModelLimitsSource};
use crate::domain::history::trim_history;
use sintra_llm::{
    Cooldowns, Message, Provider, ProviderChain, ToolSpec, Usage, estimate_messages, estimate_text,
};
use std::sync::Arc;
use tokio::task::JoinHandle;

/// The history policy of an agent.
pub(crate) struct ContextKeeper {
    options: ContextOptions,
    limits: Option<Arc<dyn ModelLimitsSource>>,
    compactor: Compactor,
    background: BackgroundCompaction,
}

impl ContextKeeper {
    pub(crate) fn new(options: ContextOptions, keep_messages: usize) -> Self {
        let compactor = Compactor::new(keep_messages);
        Self {
            options,
            limits: None,
            compactor,
            background: BackgroundCompaction::new(compactor),
        }
    }

    pub(crate) fn set_limits(&mut self, limits: Arc<dyn ModelLimitsSource>) {
        self.limits = Some(limits);
    }

    /// The history budget of a turn on `chain` whose prompt is `system` and
    /// whose tools are `tools`.
    pub(crate) fn budget(
        &self,
        chain: &ProviderChain,
        system: &[Message],
        tools: &[ToolSpec],
    ) -> HistoryBudget {
        let limits = answering(chain).and_then(|provider| {
            self.limits
                .as_ref()?
                .limits(provider.name(), provider.model())
        });
        let tools: usize = tools
            .iter()
            .map(|t| {
                estimate_text(&t.name)
                    + estimate_text(&t.description)
                    + estimate_text(&t.parameters.to_string())
            })
            .sum();
        self.options
            .budget(limits, estimate_messages(system) + tools)
    }

    /// Before a turn: swaps in a background summary of `key` that is ready,
    /// when there is one.
    pub(crate) fn take_ready(&self, key: &str, history: &mut Vec<Message>) -> bool {
        self.background.apply(key, history)
    }

    /// Before a turn: summarizes older messages when the background could
    /// not keep the history under the hard budget.
    pub(crate) async fn fit(
        &self,
        chain: &ProviderChain,
        history: &mut Vec<Message>,
        budget: &HistoryBudget,
    ) -> Option<Usage> {
        self.compactor.summarize(chain, history, budget).await
    }

    /// After a turn: starts a background summary of `history`, as the store
    /// keeps it, when it is over the soft budget.
    pub(crate) fn after_turn(
        &self,
        key: &str,
        chain: Arc<ProviderChain>,
        history: &[Message],
        budget: &HistoryBudget,
    ) -> Option<JoinHandle<()>> {
        let mut stored = history.to_vec();
        trim_history(&mut stored, budget.messages);
        if !budget.over_soft(&stored) {
            return None;
        }
        self.background.start(key, chain, stored)
    }

    /// Forgets a waiting summary of `key`.
    pub(crate) fn forget(&self, key: &str) {
        self.background.forget(key);
    }
}

/// The provider likely to answer: the first one not cooling down.
fn answering(chain: &ProviderChain) -> Option<&Arc<dyn Provider>> {
    let cooldowns = chain.cooldowns();
    chain
        .providers()
        .iter()
        .find(|p| {
            cooldowns
                .remaining(&Cooldowns::key(p.name(), p.model()))
                .is_none()
        })
        .or_else(|| chain.providers().first())
}
