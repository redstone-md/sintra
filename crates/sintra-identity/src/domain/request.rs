//! The question asked of the gate and its answer.

use crate::domain::assurance::Assurance;
use crate::domain::principal::Principal;

/// One attempted tool call, described for the access policy.
#[derive(Debug, Clone)]
pub struct AccessRequest<'a> {
    /// Who asks.
    pub principal: &'a Principal,
    /// How sure we are about who asks.
    pub assurance: Assurance,
    /// Capability of the tool, such as `media.play` or `mcp.github.create_issue`.
    pub capability: &'a str,
    /// How many people hear the answer; private data is withheld from shared rooms.
    pub audience: usize,
}

/// What the gate decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Run the tool.
    Allow,
    /// Ask the principal to confirm in the same conversation first.
    ConfirmInline,
    /// Ask the owner to confirm in a direct message first.
    ConfirmOwner,
    /// Refuse.
    Deny,
}
