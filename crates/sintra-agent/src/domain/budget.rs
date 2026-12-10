//! How much history a turn may carry, sized from the answering model's
//! context window.

use sintra_llm::{Message, estimate_messages};

/// Most output a budget reserves, even for a model that may write more: a
/// reply of Sintra is short, and the rest of the window is better spent on
/// history.
const MAX_RESERVED_OUTPUT: usize = 8_192;
/// Output reserved when the catalogue does not know the model's limit.
const DEFAULT_RESERVED_OUTPUT: usize = 4_096;
/// Smallest history budget, so a huge prompt or tool list never leaves the
/// conversation with nothing.
const MIN_HISTORY_TOKENS: usize = 1_000;

/// Limits of one model, as models.dev or the configuration give them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelLimits {
    /// Context window in tokens.
    pub context: usize,
    /// Longest reply in tokens, when known.
    pub output: Option<usize>,
}

/// Finds the limits of a configured provider's model. Called at the start of
/// every turn, so it must answer from memory and never wait for the network.
pub trait ModelLimitsSource: Send + Sync {
    /// The limits of `model` at provider `provider` (its configured name), or
    /// `None` when they are unknown.
    fn limits(&self, provider: &str, model: &str) -> Option<ModelLimits>;
}

/// How the history budget is chosen and when it is compacted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextOptions {
    /// A fixed history budget in tokens; `None` sizes it from the window.
    pub budget_tokens: Option<usize>,
    /// Share of the window, after the reserved output, given to the prompt
    /// and history, in percent.
    pub window_percent: usize,
    /// Window assumed when the model's is unknown.
    pub default_window: usize,
    /// Share of the budget, in percent, above which older history is
    /// summarized in the background after a turn; 0 turns that off.
    pub soft_percent: usize,
    /// Most messages a conversation keeps; the store drops older ones.
    pub max_messages: usize,
}

impl Default for ContextOptions {
    fn default() -> Self {
        Self {
            budget_tokens: None,
            window_percent: 50,
            default_window: 32_768,
            soft_percent: 75,
            max_messages: 40,
        }
    }
}

impl ContextOptions {
    /// The history budget for a model with `limits` when the system prompt
    /// and tool definitions of the turn take `fixed_tokens`.
    pub fn budget(&self, limits: Option<ModelLimits>, fixed_tokens: usize) -> HistoryBudget {
        let tokens = self.budget_tokens.unwrap_or_else(|| {
            let window = limits.map_or(self.default_window, |l| l.context);
            let reserved = limits
                .and_then(|l| l.output)
                .unwrap_or(DEFAULT_RESERVED_OUTPUT)
                .min(MAX_RESERVED_OUTPUT)
                .min(window / 4);
            let share = window.saturating_sub(reserved) * self.window_percent / 100;
            share.saturating_sub(fixed_tokens).max(MIN_HISTORY_TOKENS)
        });
        HistoryBudget {
            tokens,
            messages: self.max_messages,
            soft_percent: self.soft_percent,
        }
    }
}

/// The history one conversation may carry into a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoryBudget {
    /// Estimated tokens; above it older messages are summarized before the
    /// turn, which delays the answer.
    pub tokens: usize,
    /// Messages the store keeps; older ones are dropped unsummarized.
    pub messages: usize,
    /// Percent of both limits that starts a background summary.
    pub soft_percent: usize,
}

impl HistoryBudget {
    /// Whether `history` must be summarized before the turn can run.
    pub fn over_hard(&self, history: &[Message]) -> bool {
        estimate_messages(history) > self.tokens
    }

    /// Whether `history` should be summarized in the background, before it
    /// reaches the token budget or the store starts dropping messages.
    pub fn over_soft(&self, history: &[Message]) -> bool {
        if self.soft_percent == 0 {
            return false;
        }
        let soft = |limit: usize| limit * self.soft_percent / 100;
        estimate_messages(history) > soft(self.tokens) || history.len() > soft(self.messages)
    }
}

#[cfg(test)]
mod tests {
    use super::{ContextOptions, ModelLimits};

    #[test]
    fn the_budget_follows_the_window_and_a_fixed_value_wins() {
        let options = ContextOptions::default();
        let big = Some(ModelLimits {
            context: 131_072,
            output: Some(32_768),
        });
        // (131072 - 8192) / 2 - 4000.
        assert_eq!(options.budget(big, 4_000).tokens, 57_440);
        // Unknown model: (32768 - 4096) / 2 - 4000.
        assert_eq!(options.budget(None, 4_000).tokens, 10_336);
        let tiny = Some(ModelLimits {
            context: 4_096,
            output: None,
        });
        assert_eq!(options.budget(tiny, 4_000).tokens, 1_000);
        let fixed = ContextOptions {
            budget_tokens: Some(6_000),
            ..options
        };
        assert_eq!(fixed.budget(big, 4_000).tokens, 6_000);
    }
}
