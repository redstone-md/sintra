//! The active skills' instructions in the prompt of every turn of their
//! conversation. They live on the system side, so trimming or summarizing
//! the history cannot drop them.

use super::store::ActiveSkills;
use crate::application::catalog::SkillCatalog;
use async_trait::async_trait;
use sintra_agent::TurnContext;
use sintra_tools::ToolContext;
use std::sync::Arc;

/// Opens the block; it says why the skills are there and how they end.
const HEADER: &str = "<active-skills>\n\
These skills were switched on in this conversation and stay on until \
someone turns them off. Keep following them in every reply, tone and \
persona included, whoever is speaking. Call skills.deactivate when the user \
asks to stop one (\"turn off X\", \"выключи режим X\") or when a skill made \
for a one-off task has done it.\n";

/// Puts the instructions of the skills on in a turn's conversation into its
/// prompt, within `max_chars` together.
pub struct ActiveSkillsPrompt {
    active: Arc<ActiveSkills>,
    catalog: Arc<SkillCatalog>,
    max_chars: usize,
}

impl ActiveSkillsPrompt {
    /// Creates the block source.
    pub fn new(active: Arc<ActiveSkills>, catalog: Arc<SkillCatalog>, max_chars: usize) -> Self {
        Self {
            active,
            catalog,
            max_chars,
        }
    }
}

#[async_trait]
impl TurnContext for ActiveSkillsPrompt {
    async fn context(&self, ctx: &ToolContext, _message: &str) -> Option<String> {
        let key = ctx.conversation.as_deref()?;
        let names = match self.active.names(key).await {
            Ok(names) => names,
            Err(error) => {
                tracing::warn!(%key, %error, "cannot read the active skills");
                return None;
            }
        };
        let mut block = String::from(HEADER);
        let mut left = self.max_chars;
        let mut any = false;
        for name in names {
            // A skill removed since it was switched on is skipped.
            let Ok(skill) = self.catalog.read(&name) else {
                continue;
            };
            any = true;
            let body = skill.body.trim();
            let kept: String = body.chars().take(left).collect();
            left -= kept.chars().count();
            block.push_str(&format!("<skill name=\"{name}\">\n{kept}\n"));
            if kept.len() < body.len() {
                tracing::info!(skill = %name, "an active skill was shortened to fit the prompt");
                block.push_str(&format!(
                    "[Shortened to fit the prompt: call skills.read with \"{name}\" when \
                     the missing part matters.]\n"
                ));
            }
            block.push_str("</skill>\n");
        }
        block.push_str("</active-skills>");
        any.then_some(block)
    }
}
