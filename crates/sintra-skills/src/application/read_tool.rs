//! `skills.read`: loads a whole skill on demand.

use crate::application::active::store::ActiveSkills;
use crate::application::catalog::SkillCatalog;
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::DomainError;
use sintra_tools::{Risk, Tool, ToolContext, ToolOutput};
use std::sync::Arc;

/// Registry name and ACL capability of the tool.
pub const READ_TOOL: &str = "skills.read";

/// Returns a skill's instructions so the model can follow them, and switches
/// the skill on in the caller's conversation, so later turns still follow it
/// after this result has left the history. The prompt lists only names and
/// descriptions to stay small.
pub struct SkillsRead {
    catalog: Arc<SkillCatalog>,
    active: Option<Arc<ActiveSkills>>,
}

impl SkillsRead {
    /// Creates the tool; without `active` no skill stays on.
    pub fn new(catalog: Arc<SkillCatalog>, active: Option<Arc<ActiveSkills>>) -> Self {
        Self { catalog, active }
    }
}

#[async_trait]
impl Tool for SkillsRead {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: READ_TOOL.into(),
            description: "Load the full instructions of a skill from the skills list before \
                          following it. The skill then stays on in this conversation."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "name": {"type": "string", "description": "Skill name from the list"}
                },
                "required": ["name"],
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        READ_TOOL
    }

    fn risk(&self) -> Risk {
        Risk::Read
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let name = args
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let skill = self
            .catalog
            .read(name)
            .map_err(|e| DomainError::invalid(e.to_string()))?;
        let mut content = format!("Skill {}:\n\n{}", skill.meta.name, skill.body);
        if let Some(dir) = &skill.meta.dir {
            content.push_str(&format!("\n\nSkill directory: {}", dir.display()));
        }
        if let (Some(active), Some(conversation)) = (&self.active, &ctx.conversation) {
            active.activate(conversation, &skill.meta.name).await?;
            content.push_str(
                "\n\nThis skill is now on in this conversation: its instructions stay in \
                 your prompt for the next turns until skills.deactivate switches it off.",
            );
        }
        // Skills come from the owner's disk or an install the owner confirmed.
        Ok(ToolOutput {
            content,
            tainted: false,
        })
    }
}
