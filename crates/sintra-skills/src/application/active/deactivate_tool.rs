//! `skills.deactivate`: switches a skill off in the current conversation.

use super::store::ActiveSkills;
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::DomainError;
use sintra_tools::{Risk, Tool, ToolContext, ToolOutput};
use std::sync::Arc;

/// Registry name and ACL capability of the tool.
pub const DEACTIVATE_TOOL: &str = "skills.deactivate";

/// Turns off one active skill, or all of them, in the caller's conversation.
pub struct SkillsDeactivate {
    active: Arc<ActiveSkills>,
}

impl SkillsDeactivate {
    /// Creates the tool.
    pub fn new(active: Arc<ActiveSkills>) -> Self {
        Self { active }
    }
}

#[async_trait]
impl Tool for SkillsDeactivate {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: DEACTIVATE_TOOL.into(),
            description: "Switch off an active skill in this conversation, when the user asks \
                          to stop a mode or persona or a skill's one-off task is done. Without \
                          a name, switches off every active skill."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "name": {"type": "string", "description": "Active skill name"}
                },
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        DEACTIVATE_TOOL
    }

    fn risk(&self) -> Risk {
        Risk::Act
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let conversation = ctx
            .conversation
            .as_deref()
            .ok_or_else(|| DomainError::invalid("no skills are kept outside a conversation"))?;
        let name = args
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty());
        let off = self.active.deactivate(conversation, name).await?;
        let content = if off.is_empty() {
            let on = self.active.names(conversation).await?;
            format!("Nothing was switched off. Active skills: {}", list(&on))
        } else {
            format!("Switched off: {}", off.join(", "))
        };
        Ok(ToolOutput {
            content,
            tainted: false,
        })
    }
}

fn list(names: &[String]) -> String {
    if names.is_empty() {
        "none".to_owned()
    } else {
        names.join(", ")
    }
}
