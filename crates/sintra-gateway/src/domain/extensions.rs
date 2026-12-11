//! Bodies of the `/mcp` and `/skills` endpoints.

use serde::{Deserialize, Serialize};
use sintra_config::{McpServerConfig, SecretSource};
use sintra_mcp::{ServerStatus, ToolInfo};
use sintra_skills::{InstallPreview, LockState, SkillTier};

/// `GET /mcp`.
#[derive(Debug, Clone, Serialize)]
pub struct McpDto {
    /// Turns a found tool stays offered.
    pub promote_turns: u8,
    /// Most results of one `tools.search`.
    pub search_results: u8,
    /// Servers in configuration order.
    pub servers: Vec<McpServerDto>,
}

/// One server: its entry, live status, tools and referenced secrets.
#[derive(Debug, Clone, Serialize)]
pub struct McpServerDto {
    /// The `[[mcp.servers]]` entry; secrets appear only as `${NAME}`.
    pub config: McpServerConfig,
    /// Connection state.
    pub status: ServerStatus,
    /// Tools listed at the last connection.
    pub tools: Vec<ToolInfo>,
    /// Secrets the entry references and where each is set, never values.
    pub secrets: Vec<SecretRefDto>,
}

/// A secret an MCP entry references.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SecretRefDto {
    /// The name inside `${...}`.
    pub name: String,
    /// Where it is set; `None` when it is missing.
    pub source: Option<SecretSource>,
}

/// One skill in `GET /skills`.
#[derive(Debug, Clone, Serialize)]
pub struct SkillDto {
    /// Name.
    pub name: String,
    /// Description.
    pub description: String,
    /// Where it was found.
    pub tier: SkillTier,
    /// Install source from `skills.lock`.
    pub source: Option<String>,
    /// Whether the files still match the lock.
    pub lock: LockState,
    /// Whether the model may use it.
    pub enabled: bool,
    /// Whether the dashboard edits it in place: workspace skills only.
    pub editable: bool,
}

/// `GET /skills/{name}`: a skill with its instructions.
#[derive(Debug, Clone, Serialize)]
pub struct SkillDetailDto {
    /// What the list shows.
    #[serde(flatten)]
    pub summary: SkillDto,
    /// `SKILL.md` without the frontmatter.
    pub body: String,
}

/// `POST /skills/{name}/copy`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyRequest {
    /// Name of the copy; the same name overrides a builtin or installed skill.
    #[serde(default)]
    pub name: Option<String>,
}

/// `POST /skills/install`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstallRequest {
    /// `owner/repo/path[@ref]` or a GitHub URL.
    pub source: String,
    /// The SHA-256 from the preview; without it only a preview is made.
    #[serde(default)]
    pub sha256: Option<String>,
}

/// `POST /skills/active/deactivate`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeactivateRequest {
    /// History key of the conversation, as `GET /skills/active` lists it.
    pub conversation: String,
    /// The skill to switch off; every skill when missing.
    #[serde(default)]
    pub name: Option<String>,
}

/// Answer of `POST /skills/install`.
#[derive(Debug, Clone, Serialize)]
pub struct InstallResponse {
    /// What was or would be installed.
    pub preview: InstallPreview,
    /// `false` for a preview.
    pub installed: bool,
}
