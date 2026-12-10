//! `tools.search`: finds hidden tools and promotes them.

use crate::application::manager::McpManager;
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_identity::{AccessRequest, Decision, ToolGate};
use sintra_llm::ToolSpec;
use sintra_shared::DomainError;
use sintra_tools::{Risk, Tool, ToolContext, ToolOutput};
use std::sync::Arc;

/// Registry name and ACL capability of the search tool.
pub const SEARCH_TOOL: &str = "tools.search";

/// Searches the tools of hidden and deferred servers by keywords (BM25) and
/// offers the matches the caller may use for the next turns. Deferred
/// servers connect on the first search.
pub struct ToolSearch {
    manager: Arc<McpManager>,
    gate: ToolGate,
}

impl ToolSearch {
    /// Creates the tool; `gate` drops matches the caller may not use.
    pub fn new(manager: Arc<McpManager>, gate: ToolGate) -> Self {
        Self { manager, gate }
    }
}

#[async_trait]
impl Tool for ToolSearch {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: SEARCH_TOOL.into(),
            description: "Find more tools by keywords when none of the offered tools fits, \
                          for example \"read file\" or \"github issues\". Matching tools \
                          become callable right away."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "minLength": 1,
                        "maxLength": 200,
                        "description": "What the tool should do, in English keywords"
                    }
                },
                "required": ["query"],
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        SEARCH_TOOL
    }

    fn risk(&self) -> Risk {
        Risk::Read
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let query = args
            .get("query")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|q| !q.is_empty())
            .ok_or_else(|| DomainError::invalid("query is empty"))?;
        self.manager.connect_deferred().await;
        let (turns, limit) = self.manager.discovery_limits();
        let hidden = self.manager.hidden_tools();
        let found: Vec<(String, String)> = self
            .manager
            .search(query, usize::from(limit) * 3)
            .into_iter()
            .filter_map(|name| hidden.iter().find(|t| t.spec().name == name).cloned())
            .filter(|tool| self.allowed(tool.as_ref(), ctx))
            .take(limit.into())
            .map(|tool| {
                let spec = tool.spec();
                (spec.name, spec.description)
            })
            .collect();
        if found.is_empty() {
            return Ok(ToolOutput {
                content: format!("No tool matches \"{query}\"."),
                tainted: false,
            });
        }
        let names: Vec<String> = found.iter().map(|(name, _)| name.clone()).collect();
        self.manager.promotions().promote(ctx, &names, turns);
        let tools: Vec<Value> = found
            .into_iter()
            .map(|(name, description)| json!({"name": name, "description": description}))
            .collect();
        let content = json!({
            "tools": tools,
            "note": format!("These tools can be called now and for the next {turns} turns."),
        });
        Ok(ToolOutput {
            content: content.to_string(),
            // Names and descriptions come from the MCP servers.
            tainted: true,
        })
    }
}

impl ToolSearch {
    fn allowed(&self, tool: &dyn Tool, ctx: &ToolContext) -> bool {
        self.gate.check(&AccessRequest {
            principal: &ctx.principal,
            assurance: ctx.assurance,
            capability: tool.capability(),
            audience: ctx.audience,
        }) != Decision::Deny
    }
}
