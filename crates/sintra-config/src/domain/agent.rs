//! Limits of the agent loop and its conversation memory.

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
    /// Messages kept per conversation; older ones are dropped.
    pub history_messages: usize,
    /// Estimated history tokens above which older messages are summarized
    /// into one note; 0 turns summaries off.
    pub summary_after_tokens: usize,
    /// Latest messages a summary leaves word for word.
    pub summary_keep_messages: usize,
    /// Most characters of active skills' instructions in each prompt.
    pub active_skills_chars: usize,
    /// `[agent.persona]`: the assistant's name, character and default tone.
    pub persona: PersonaConfig,
}

impl AgentConfig {
    /// Allowed `max_tool_rounds`.
    pub const TOOL_ROUNDS: RangeInclusive<usize> = 1..=30;
    /// Allowed `history_messages`.
    pub const HISTORY_MESSAGES: RangeInclusive<usize> = 4..=500;
    /// Allowed `summary_after_tokens`, besides 0.
    pub const SUMMARY_AFTER_TOKENS: RangeInclusive<usize> = 500..=200_000;
    /// Allowed `summary_keep_messages`; it must also stay below
    /// `history_messages`.
    pub const SUMMARY_KEEP_MESSAGES: RangeInclusive<usize> = 2..=100;
    /// Allowed `active_skills_chars`.
    pub const ACTIVE_SKILLS_CHARS: RangeInclusive<usize> = 500..=50_000;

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
        if self.summary_after_tokens != 0 {
            check(
                "summary_after_tokens",
                self.summary_after_tokens,
                &Self::SUMMARY_AFTER_TOKENS,
            )?;
        }
        check(
            "summary_keep_messages",
            self.summary_keep_messages,
            &Self::SUMMARY_KEEP_MESSAGES,
        )?;
        check(
            "active_skills_chars",
            self.active_skills_chars,
            &Self::ACTIVE_SKILLS_CHARS,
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
            summary_after_tokens: 6_000,
            summary_keep_messages: 10,
            active_skills_chars: 6_000,
            persona: PersonaConfig::default(),
        }
    }
}
