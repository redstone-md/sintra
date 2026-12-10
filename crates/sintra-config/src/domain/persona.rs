//! The `[agent.persona]` section: who the assistant is for everyone.

use serde::{Deserialize, Serialize};

/// The assistant-wide persona. A person's own tone, set with `profile.set`
/// or in the dashboard, replaces `tone` for that person.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct PersonaConfig {
    /// The assistant's name, such as `Sintra`.
    pub name: String,
    /// Free text about its character, added to the system prompt.
    pub personality: String,
    /// Default reply tone, such as "friendly, with a little humour".
    pub tone: String,
}

impl PersonaConfig {
    /// Longest name, in characters.
    pub const MAX_NAME: usize = 40;
    /// Longest personality text, in characters.
    pub const MAX_PERSONALITY: usize = 1000;
    /// Longest tone, in characters.
    pub const MAX_TONE: usize = 200;

    /// Checks the lengths.
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("agent.persona.name is empty".into());
        }
        for (field, value, max) in [
            ("name", &self.name, Self::MAX_NAME),
            ("personality", &self.personality, Self::MAX_PERSONALITY),
            ("tone", &self.tone, Self::MAX_TONE),
        ] {
            if value.chars().count() > max {
                return Err(format!(
                    "agent.persona.{field} is longer than {max} characters"
                ));
            }
        }
        Ok(())
    }
}

impl Default for PersonaConfig {
    fn default() -> Self {
        Self {
            name: "Sintra".into(),
            personality: String::new(),
            tone: String::new(),
        }
    }
}
