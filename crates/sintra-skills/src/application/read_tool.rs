//! `skills.read`: loads a whole skill on demand.

use crate::application::catalog::SkillCatalog;
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::DomainError;
use sintra_tools::{Risk, Tool, ToolContext, ToolOutput};
use std::sync::Arc;

/// Registry name and ACL capability of the tool.
pub const READ_TOOL: &str = "skills.read";

/// Returns a skill's instructions so the model can follow them. The prompt
/// lists only names and descriptions to stay small.
pub struct SkillsRead {
    catalog: Arc<SkillCatalog>,
}

impl SkillsRead {
    /// Creates the tool.
    pub fn new(catalog: Arc<SkillCatalog>) -> Self {
        Self { catalog }
    }
}

#[async_trait]
impl Tool for SkillsRead {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: READ_TOOL.into(),
            description: "Load the full instructions of a skill from the skills list before \
                          following it."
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

    async fn call(&self, _ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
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
        // Skills come from the owner's disk or an install the owner confirmed.
        Ok(ToolOutput {
            content,
            tainted: false,
        })
    }
}
