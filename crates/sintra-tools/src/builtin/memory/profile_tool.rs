//! `profile.set`: how to talk to the user, and their city and time zone.

use crate::builtin::common::args;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_memory::{MemoryService, ProfileField, render};
use sintra_shared::DomainError;
use std::sync::Arc;

/// Sets one field of the caller's profile.
pub(crate) struct ProfileTool {
    memory: Arc<MemoryService>,
}

impl ProfileTool {
    /// Creates the tool.
    pub(crate) fn new(memory: Arc<MemoryService>) -> Self {
        Self { memory }
    }
}

#[async_trait]
impl Tool for ProfileTool {
    fn spec(&self) -> ToolSpec {
        let fields: Vec<&str> = ProfileField::ALL.iter().map(|f| f.name()).collect();
        ToolSpec {
            name: "profile.set".into(),
            description: "Change how to talk to the user, or their city or time zone. \
                          tone: free text (\"с юмором\", \"formal\"); address: informal or \
                          formal (\"говори со мной на ты\" is informal); length: short, normal \
                          or detailed (\"короче\" is short); language: ru or en; call_me: the \
                          name to use; home_city: the default place for weather; timezone: \
                          IANA name. An empty value resets the field."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "field": { "type": "string", "enum": fields },
                    "value": { "type": "string" }
                },
                "required": ["field", "value"],
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        "profile.set"
    }

    fn risk(&self) -> Risk {
        Risk::Act
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let field = ProfileField::parse(args::text(&args, "field")?)
            .ok_or_else(|| DomainError::invalid("unknown profile field"))?;
        let value = args::optional_text(&args, "value");
        let profile = self
            .memory
            .set_profile(&ctx.principal.id, field, value)
            .await?;
        Ok(ToolOutput {
            content: render::profile(&profile, ctx.principal.locale),
            tainted: false,
        })
    }
}
