//! The port every tool implements.

use async_trait::async_trait;
use sintra_identity::{Assurance, Principal};
use sintra_llm::ToolSpec;
use sintra_shared::{DomainError, Origin};

/// How much harm a call can do. Drives confirmation rules and parallelism.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risk {
    /// Reads data: time, now playing, search.
    Read,
    /// Changes local state: play music, set a timer.
    Act,
    /// Affects other people or systems: kick a user, run a container.
    Sensitive,
    /// Sends data outside: post to an API, send a message.
    Exfil,
}

/// Who calls and where, for the tool and the gate.
#[derive(Debug, Clone)]
pub struct ToolContext {
    /// The caller.
    pub principal: Principal,
    /// How sure we are about the caller.
    pub assurance: Assurance,
    /// How many people hear the answer.
    pub audience: usize,
    /// The chat account and conversation behind the call; `None` for the
    /// dashboard and the CLI. Voice tools use it to find the caller's room.
    pub origin: Option<Origin>,
    /// History key of the conversation the turn belongs to, such as
    /// `discord:123` or `dashboard:<session>`; `None` when the turn keeps no
    /// history (scheduled tasks, a one-off CLI message). Skills switched on
    /// for a conversation are kept under it.
    pub conversation: Option<String>,
}

/// A tool result returned to the model.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolOutput {
    /// Text or JSON for the model.
    pub content: String,
    /// True when the content came from an untrusted source (web page, MCP server,
    /// skill script) and may carry prompt injection.
    pub tainted: bool,
}

/// A callable tool.
#[async_trait]
pub trait Tool: Send + Sync {
    /// Name, description and argument schema for the model.
    fn spec(&self) -> ToolSpec;

    /// Capability checked by the ACL, usually equal to the name.
    fn capability(&self) -> &str;

    /// Harm level.
    fn risk(&self) -> Risk;

    /// Runs the call. Arguments were validated against the schema before this.
    async fn call(
        &self,
        ctx: &ToolContext,
        args: serde_json::Value,
    ) -> Result<ToolOutput, DomainError>;
}
