//! An MCP server tool as a registry [`Tool`].

use crate::application::output::render;
use crate::application::server::ServerHandle;
use crate::domain::error::McpError;
use crate::domain::naming::tool_name;
use crate::domain::status::ToolInfo;
use async_trait::async_trait;
use serde_json::Value;
use sintra_config::ToolRisk;
use sintra_llm::ToolSpec;
use sintra_shared::DomainError;
use sintra_tools::{Risk, Tool, ToolContext, ToolOutput};
use std::collections::BTreeSet;
use std::sync::{Arc, Weak};

/// Longest description sent to the model; server descriptions can be pages.
const MAX_DESCRIPTION: usize = 1_000;

/// One tool of one server. Holds its server weakly: a removed server's
/// tools fail instead of keeping the server alive.
pub struct McpTool {
    server: Weak<ServerHandle>,
    spec: ToolSpec,
    original: String,
    capability: String,
    risk: Risk,
    max_output: usize,
}

impl McpTool {
    /// Info for every tool `server` listed, and the tool itself for those
    /// switched on.
    pub(crate) fn build_all(
        server: &Arc<ServerHandle>,
        listed: &[rmcp::model::Tool],
    ) -> Vec<(ToolInfo, Option<Arc<McpTool>>)> {
        let config = server.config();
        let mut seen = BTreeSet::new();
        let mut built = Vec::with_capacity(listed.len());
        for tool in listed {
            let original = tool.name.to_string();
            let name = tool_name(&config.name, &original);
            if !seen.insert(name.clone()) {
                tracing::warn!(server = %config.name, tool = %original, "skipped a repeated tool name");
                continue;
            }
            let description = describe(tool);
            let info = ToolInfo {
                name: name.clone(),
                original: original.clone(),
                description: description.clone(),
                enabled: config.tool_enabled(&original),
                capability: config.capability_of(&original),
                risk: config.risk_of(&original),
            };
            let made = info.enabled.then(|| {
                Arc::new(McpTool {
                    server: Arc::downgrade(server),
                    spec: ToolSpec {
                        name,
                        description,
                        parameters: schema(tool),
                    },
                    original,
                    capability: info.capability.clone(),
                    risk: risk(info.risk),
                    max_output: config.max_output_chars as usize,
                })
            });
            built.push((info, made));
        }
        built
    }

    /// The server's own name for the tool.
    pub fn original(&self) -> &str {
        &self.original
    }
}

#[async_trait]
impl Tool for McpTool {
    fn spec(&self) -> ToolSpec {
        self.spec.clone()
    }

    fn capability(&self) -> &str {
        &self.capability
    }

    fn risk(&self) -> Risk {
        self.risk
    }

    async fn call(&self, _ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let server = self
            .server
            .upgrade()
            .ok_or_else(|| DomainError::unavailable("the MCP server was removed"))?;
        let arguments = match args {
            Value::Object(map) => map,
            _ => serde_json::Map::new(),
        };
        let content = match server.call(&self.original, arguments).await {
            Ok(result) => render(&result, self.max_output),
            // The server wrote this message, so it travels as untrusted output.
            Err(McpError::Call(message)) => format!("the MCP call failed: {message}"),
            Err(error) => {
                let name = &server.config().name;
                return Err(DomainError::unavailable(format!("{name}: {error}")));
            }
        };
        Ok(ToolOutput {
            content,
            tainted: true,
        })
    }
}

fn describe(tool: &rmcp::model::Tool) -> String {
    let text = tool
        .description
        .as_deref()
        .or(tool.title.as_deref())
        .unwrap_or("MCP tool")
        .trim();
    match text.char_indices().nth(MAX_DESCRIPTION) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text.to_owned(),
    }
}

/// The input schema as an object schema; `$schema` is dropped because some
/// providers reject it.
fn schema(tool: &rmcp::model::Tool) -> Value {
    let mut schema = (*tool.input_schema).clone();
    schema.remove("$schema");
    schema
        .entry("type")
        .or_insert_with(|| Value::String("object".into()));
    Value::Object(schema)
}

fn risk(risk: ToolRisk) -> Risk {
    match risk {
        ToolRisk::Read => Risk::Read,
        ToolRisk::Act => Risk::Act,
        ToolRisk::Sensitive => Risk::Sensitive,
        ToolRisk::Exfil => Risk::Exfil,
    }
}
