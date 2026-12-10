//! Limits of the agent loop and its conversation memory.

use crate::domain::context_budget::ContextBudget;
use crate::domain::persona::PersonaConfig;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// The `[agent]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct AgentConfig {
    /// Completions with tool calls in one turn before the model must answer
    /// in text.
    pub max_tool_rounds: usize,
    /// Messages kept per conversation, an upper bound beside the token
    /// budget; older ones are summarized before they would be dropped.
    pub history_messages: usize,
    /// Estimated history tokens a turn may carry: `"auto"` sizes it from
    /// the answering model's context window, a number fixes it. Above it
    /// older messages are summarized before the turn.
    pub context_budget: ContextBudget,
    /// Share of the model's window, after the reserved output, that
    /// `"auto"` gives to the prompt, tools and history, in percent.
    pub context_percent: usize,
    /// Window assumed when neither the provider's `context_window` nor
    /// models.dev knows the model's.
    pub default_context_window: usize,
    /// Share of the budget or of `history_messages`, in percent, above
    /// which older messages are summarized in the background after a
    /// turn; 0 turns that off.
    pub soft_compact_percent: usize,
    /// Latest messages a summary leaves word for word.
    pub summary_keep_messages: usize,
    /// Most characters of active skills' instructions in each prompt.
    pub active_skills_chars: usize,
    /// Replaced by `context_budget`: still read so older files load, but
    /// ignored and never written back.
    #[serde(skip_serializing)]
    pub summary_after_tokens: Option<usize>,
    /// `[agent.persona]`: the assistant's name, character and default tone.
    pub persona: PersonaConfig,
}

impl AgentConfig {
    /// Allowed `max_tool_rounds`.
    pub const TOOL_ROUNDS: RangeInclusive<usize> = 1..=30;
    /// Allowed `history_messages`.
    pub const HISTORY_MESSAGES: RangeInclusive<usize> = 4..=500;
    /// Allowed fixed `context_budget`.
    pub const CONTEXT_BUDGET: RangeInclusive<usize> = 500..=1_000_000;
    /// Allowed `context_percent`.
    pub const CONTEXT_PERCENT: RangeInclusive<usize> = 10..=90;
    /// Allowed `default_context_window`.
    pub const CONTEXT_WINDOW: RangeInclusive<usize> = 2_048..=10_000_000;
    /// Allowed `soft_compact_percent`, besides 0.
    pub const SOFT_COMPACT_PERCENT: RangeInclusive<usize> = 30..=95;
    /// Allowed `active_skills_chars`.
    pub const ACTIVE_SKILLS_CHARS: RangeInclusive<usize> = 500..=50_000;
    /// Allowed `summary_keep_messages`; it must also stay below
    /// `history_messages`.
    pub const SUMMARY_KEEP_MESSAGES: RangeInclusive<usize> = 2..=100;

    /// Checks the ranges.
    pub fn validate(&self) -> Result<(), String> {
        let check = |name: &str, value: usize, range: &RangeInclusive<usize>| {
            if range.contains(&value) {
                Ok(())
            } else {
                Err(format!(
                    "agent.{name} must be between {} and {}",
                    range.start(),
                    range.end()
                ))
            }
        };
        check("max_tool_rounds", self.max_tool_rounds, &Self::TOOL_ROUNDS)?;
        check(
            "history_messages",
            self.history_messages,
            &Self::HISTORY_MESSAGES,
        )?;
        if let Some(tokens) = self.context_budget.tokens() {
            check("context_budget", tokens, &Self::CONTEXT_BUDGET)?;
        }
        check(
            "context_percent",
            self.context_percent,
            &Self::CONTEXT_PERCENT,
        )?;
        check(
            "default_context_window",
            self.default_context_window,
            &Self::CONTEXT_WINDOW,
        )?;
        if self.soft_compact_percent != 0 {
            check(
                "soft_compact_percent",
                self.soft_compact_percent,
                &Self::SOFT_COMPACT_PERCENT,
            )?;
        }
        check(
            "active_skills_chars",
            self.active_skills_chars,
            &Self::ACTIVE_SKILLS_CHARS,
        )?;
        check(
            "summary_keep_messages",
            self.summary_keep_messages,
            &Self::SUMMARY_KEEP_MESSAGES,
        )?;
        if self.summary_keep_messages >= self.history_messages {
            return Err("agent.summary_keep_messages must be below agent.history_messages".into());
        }
        self.persona.validate()
    }
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_tool_rounds: 6,
            history_messages: 40,
            context_budget: ContextBudget::Auto,
            context_percent: 50,
            default_context_window: 32_768,
            soft_compact_percent: 75,
            summary_keep_messages: 10,
            active_skills_chars: 6_000,
            summary_after_tokens: None,
            persona: PersonaConfig::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::config::Config;
    use crate::domain::context_budget::ContextBudget;

    #[test]
    fn the_budget_is_auto_or_tokens_and_the_old_key_is_dropped() {
        let example = include_str!("../../../../configs/sintra.example.toml");
        let config = Config::from_toml(example).unwrap();
        assert_eq!(config.agent.context_budget, ContextBudget::Auto);
        let fixed = example.replace(
            "context_budget = \"auto\"",
            "context_budget = 8000\nsummary_after_tokens = 6000",
        );
        let config = Config::from_toml(&fixed).unwrap();
        assert_eq!(config.agent.context_budget, ContextBudget::Tokens(8000));
        let saved = config.to_toml().unwrap();
        assert!(saved.contains("context_budget = 8000"), "{saved}");
        assert!(!saved.contains("summary_after_tokens"), "{saved}");
        let word = example.replace("context_budget = \"auto\"", "context_budget = \"big\"");
        assert!(Config::from_toml(&word).is_err());
    }
}
