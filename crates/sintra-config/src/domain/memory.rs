//! The `[memory]` section: long-term facts and profiles kept per person.

use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// The `[memory]` section. Read on every turn and tool call, except
/// `enabled`, which a restart applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct MemoryConfig {
    /// Whether the agent gets the memory tools and the per-person prompt block.
    pub enabled: bool,
    /// Facts kept per person; when full, the oldest inferred fact makes room,
    /// and an explicit request is refused if there is none.
    pub max_facts_per_person: usize,
    /// Longest "what you know about this person" block, in characters.
    pub prompt_budget_chars: usize,
    /// Facts matching the message added to the block, besides keyed and
    /// pinned ones.
    pub prompt_facts: usize,
    /// Whether the model may store stable facts the person states about
    /// themselves without being asked. Off: only explicit requests
    /// ("remember that...") are stored.
    pub auto_remember: bool,
    /// Whether a turn also sees the speaker's recent messages from their
    /// other conversations: voice rooms, text chats and the dashboard.
    pub shared_context: bool,
    /// Most messages from other conversations added to a turn.
    pub shared_context_messages: usize,
    /// How far back those messages reach, in hours; older ones are not shown.
    pub shared_context_hours: usize,
    /// Longest block of those messages, in characters.
    pub shared_context_chars: usize,
    /// Whose other conversations a group chat or a voice room with others
    /// may see.
    pub shared_context_in_groups: GroupSharing,
}

/// Whose recent messages from other conversations are added to a turn that
/// several people read or hear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum GroupSharing {
    /// Nobody's: group turns see only their own conversation.
    Never,
    /// Only a speaker with the `owner` role.
    #[default]
    Owner,
    /// Every speaker's.
    Everyone,
}

impl MemoryConfig {
    /// Allowed `max_facts_per_person`.
    pub const MAX_FACTS: RangeInclusive<usize> = 10..=1000;
    /// Allowed `prompt_budget_chars`.
    pub const PROMPT_BUDGET: RangeInclusive<usize> = 200..=8000;
    /// Allowed `prompt_facts`.
    pub const PROMPT_FACTS: RangeInclusive<usize> = 0..=50;
    /// Allowed `shared_context_messages`.
    pub const SHARED_MESSAGES: RangeInclusive<usize> = 1..=40;
    /// Allowed `shared_context_hours`: up to a week, as long as the
    /// messages are kept.
    pub const SHARED_HOURS: RangeInclusive<usize> = 1..=168;
    /// Allowed `shared_context_chars`.
    pub const SHARED_CHARS: RangeInclusive<usize> = 200..=4000;

    /// Checks the ranges.
    pub fn validate(&self) -> Result<(), String> {
        let check = |name: &str, value: usize, range: RangeInclusive<usize>| {
            if range.contains(&value) {
                Ok(())
            } else {
                Err(format!(
                    "memory.{name} must be between {} and {}",
                    range.start(),
                    range.end()
                ))
            }
        };
        check(
            "max_facts_per_person",
            self.max_facts_per_person,
            Self::MAX_FACTS,
        )?;
        check(
            "prompt_budget_chars",
            self.prompt_budget_chars,
            Self::PROMPT_BUDGET,
        )?;
        check("prompt_facts", self.prompt_facts, Self::PROMPT_FACTS)?;
        check(
            "shared_context_messages",
            self.shared_context_messages,
            Self::SHARED_MESSAGES,
        )?;
        check(
            "shared_context_hours",
            self.shared_context_hours,
            Self::SHARED_HOURS,
        )?;
        check(
            "shared_context_chars",
            self.shared_context_chars,
            Self::SHARED_CHARS,
        )
    }
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_facts_per_person: 100,
            prompt_budget_chars: 1200,
            prompt_facts: 8,
            auto_remember: false,
            shared_context: true,
            shared_context_messages: 8,
            shared_context_hours: 12,
            shared_context_chars: 1000,
            shared_context_in_groups: GroupSharing::Owner,
        }
    }
}
