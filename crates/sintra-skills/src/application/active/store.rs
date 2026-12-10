//! Which skills are on in which conversation, kept in the runtime state so
//! they survive a restart.

use async_trait::async_trait;
use serde::Serialize;
use sintra_agent::ConversationState;
use sintra_shared::{DomainError, StateStore};
use std::sync::Arc;

/// Runtime-state scope of the active skills; the key is the conversation.
const SCOPE: &str = "skills.active";
/// Most skills on at once in one conversation; switching on another drops
/// the oldest, so the prompt cannot grow without bound.
pub const MAX_ACTIVE: usize = 3;

/// The skills on in one conversation, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConversationSkills {
    /// History key, such as `discord:123` or `dashboard:<session>`.
    pub conversation: String,
    /// Skill names.
    pub skills: Vec<String>,
}

/// Active skills by conversation over a [`StateStore`].
pub struct ActiveSkills {
    state: Arc<dyn StateStore>,
}

impl ActiveSkills {
    /// Creates the store.
    pub fn new(state: Arc<dyn StateStore>) -> Self {
        Self { state }
    }

    /// The skills on in `conversation`, oldest first.
    pub async fn names(&self, conversation: &str) -> Result<Vec<String>, DomainError> {
        Ok(self
            .all()
            .await?
            .into_iter()
            .find(|entry| entry.conversation == conversation)
            .map(|entry| entry.skills)
            .unwrap_or_default())
    }

    /// Every conversation with a skill on.
    pub async fn all(&self) -> Result<Vec<ConversationSkills>, DomainError> {
        let saved = self.state.load(SCOPE, None).await?;
        Ok(saved
            .into_iter()
            .filter_map(|entry| {
                let skills: Vec<String> = serde_json::from_str(&entry.value).ok()?;
                (!skills.is_empty()).then_some(ConversationSkills {
                    conversation: entry.key,
                    skills,
                })
            })
            .collect())
    }

    /// Switches `name` on in `conversation`, as the newest, and returns the
    /// skills on afterwards.
    pub async fn activate(
        &self,
        conversation: &str,
        name: &str,
    ) -> Result<Vec<String>, DomainError> {
        let mut skills = self.names(conversation).await?;
        skills.retain(|skill| skill != name);
        skills.push(name.to_owned());
        let excess = skills.len().saturating_sub(MAX_ACTIVE);
        skills.drain(..excess);
        self.write(conversation, &skills).await?;
        Ok(skills)
    }

    /// Switches `name` off in `conversation`, or every skill when `name` is
    /// `None`, and returns the skills switched off.
    pub async fn deactivate(
        &self,
        conversation: &str,
        name: Option<&str>,
    ) -> Result<Vec<String>, DomainError> {
        let mut skills = self.names(conversation).await?;
        let off: Vec<String> = match name {
            Some(name) => skills
                .iter()
                .filter(|skill| skill.eq_ignore_ascii_case(name))
                .cloned()
                .collect(),
            None => skills.clone(),
        };
        skills.retain(|skill| !off.contains(skill));
        self.write(conversation, &skills).await?;
        Ok(off)
    }

    async fn write(&self, conversation: &str, skills: &[String]) -> Result<(), DomainError> {
        if skills.is_empty() {
            return self.state.remove(SCOPE, conversation).await;
        }
        let value = serde_json::to_string(skills)
            .map_err(|e| DomainError::invalid(format!("encode active skills: {e}")))?;
        self.state.save(SCOPE, conversation, value).await
    }
}

#[async_trait]
impl ConversationState for ActiveSkills {
    async fn forget(&self, key: &str) {
        if let Err(error) = self.state.remove(SCOPE, key).await {
            tracing::warn!(%key, %error, "cannot switch off the skills of a cleared conversation");
        }
    }
}
