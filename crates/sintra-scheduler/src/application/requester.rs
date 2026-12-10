//! Who asks the scheduler for something, and from where.

use sintra_identity::{Assurance, Principal};
use sintra_shared::Origin;

/// The caller of a scheduler use case: the same facts a tool call carries.
#[derive(Debug, Clone)]
pub struct Requester {
    /// The caller.
    pub principal: Principal,
    /// How sure the identity is.
    pub assurance: Assurance,
    /// People who read or hear the conversation.
    pub audience: usize,
    /// The chat behind the request; `None` for the dashboard and the CLI.
    pub origin: Option<Origin>,
}
