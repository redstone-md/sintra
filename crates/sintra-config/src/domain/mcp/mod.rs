//! The `[mcp]` section: MCP servers whose tools the agent may call.

mod template;
mod validate;

pub use template::{expand, secret_refs};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The `[mcp]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct McpConfig {
    /// Turns a tool found by `tools.search` stays offered to the model.
    #[serde(default = "default_promote_turns")]
    pub promote_turns: u8,
    /// Most tools one `tools.search` call returns.
    #[serde(default = "default_search_results")]
    pub search_results: u8,
    /// `[[mcp.servers]]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub servers: Vec<McpServerConfig>,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            promote_turns: default_promote_turns(),
            search_results: default_search_results(),
            servers: Vec::new(),
        }
    }
}

impl McpConfig {
    /// The server called `name`.
    pub fn server(&self, name: &str) -> Option<&McpServerConfig> {
        self.servers.iter().find(|s| s.name == name)
    }

    /// Adds `server`, or replaces the one with its name.
    pub fn upsert(&mut self, server: McpServerConfig) {
        match self.servers.iter_mut().find(|s| s.name == server.name) {
            Some(slot) => *slot = server,
            None => self.servers.push(server),
        }
    }

    /// Removes the server called `name`; `false` when there is none.
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.servers.len();
        self.servers.retain(|s| s.name != name);
        self.servers.len() != before
    }
}

/// How much harm a tool call can do, as configured. Mirrors the tool
/// registry's risk levels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolRisk {
    /// Reads data.
    Read,
    /// Changes local state; the default for MCP tools.
    #[default]
    Act,
    /// Affects other people or systems.
    Sensitive,
    /// Sends data outside.
    Exfil,
}

/// One `[[mcp.servers]]` entry: a child process (`command`) or a streamable
/// HTTP endpoint (`url`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct McpServerConfig {
    /// Lowercase name used in tool names: `mcp.<name>.<tool>`.
    pub name: String,
    /// Connect to the server and offer its tools.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Program of a stdio server, such as `npx` or a native binary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Arguments of `command`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    /// Environment of the child; values may reference secrets as `${NAME}`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    /// File of `KEY=value` lines added to the child's environment; relative
    /// paths start at the directory of `sintra.toml`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_file: Option<PathBuf>,
    /// Endpoint of a streamable HTTP server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// HTTP headers; values may reference secrets as `${NAME}`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, String>,
    /// Keep the tools out of the prompt until `tools.search` finds them.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    /// Connect on first use instead of at start; implies `hidden`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub deferred: bool,
    /// Seconds allowed for connecting and for each tool call.
    #[serde(default = "default_timeout")]
    pub timeout_secs: u16,
    /// Longest tool output passed on, in characters; longer output is cut
    /// with a note. Stays under the agent's own 8000-character cut so the
    /// note survives.
    #[serde(default = "default_max_output")]
    pub max_output_chars: u32,
    /// ACL capability of the server's tools [default: `mcp.<name>`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability: Option<String>,
    /// Risk of the server's tools.
    #[serde(default)]
    pub risk: ToolRisk,
    /// Settings of single tools, by the server's own tool name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tools: BTreeMap<String, McpToolConfig>,
}

impl McpServerConfig {
    /// Allowed `timeout_secs`.
    pub const TIMEOUT_SECS: std::ops::RangeInclusive<u16> = 1..=600;
    /// Allowed `max_output_chars`.
    pub const MAX_OUTPUT_CHARS: std::ops::RangeInclusive<u32> = 500..=7_500;

    /// Whether its tools stay out of the prompt until found.
    pub fn is_hidden(&self) -> bool {
        self.hidden || self.deferred
    }

    /// The ACL capability of `tool`: its own, the server's or `mcp.<name>`.
    pub fn capability_of(&self, tool: &str) -> String {
        self.tools
            .get(tool)
            .and_then(|t| t.capability.clone())
            .or_else(|| self.capability.clone())
            .unwrap_or_else(|| format!("mcp.{}", self.name))
    }

    /// The risk of `tool`: its own or the server's.
    pub fn risk_of(&self, tool: &str) -> ToolRisk {
        self.tools
            .get(tool)
            .and_then(|t| t.risk)
            .unwrap_or(self.risk)
    }

    /// Whether `tool` is switched on.
    pub fn tool_enabled(&self, tool: &str) -> bool {
        self.tools.get(tool).is_none_or(|t| t.enabled)
    }
}

/// `[mcp.servers.tools.<tool>]`: overrides for one tool.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct McpToolConfig {
    /// Offer the tool.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// ACL capability of this tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability: Option<String>,
    /// Risk of this tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk: Option<ToolRisk>,
}

fn default_true() -> bool {
    true
}

fn is_false(value: &bool) -> bool {
    !value
}

fn default_promote_turns() -> u8 {
    3
}

fn default_search_results() -> u8 {
    5
}

fn default_timeout() -> u16 {
    30
}

fn default_max_output() -> u32 {
    6_000
}
