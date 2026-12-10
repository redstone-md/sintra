//! ACL checks the scheduler makes beyond the tool's own capability.

use crate::application::requester::Requester;
use crate::domain::error::ScheduleError;
use sintra_identity::{AccessRequest, Decision, ToolGate};

/// Capability to set reminders, timers and tasks for another person.
pub const OTHERS_CAPABILITY: &str = "remind.others";
/// Capability to send `message.send` to another person or to a chat the
/// caller is not writing from.
pub const MESSAGE_OTHERS_CAPABILITY: &str = "message.others";

/// Allows `capability` for the requester, or refuses. Only a plain allow
/// counts: a scheduled job has nobody to confirm it when it runs.
pub(crate) fn require(
    gate: &ToolGate,
    requester: &Requester,
    capability: &str,
) -> Result<(), ScheduleError> {
    let decision = gate.check(&AccessRequest {
        principal: &requester.principal,
        assurance: requester.assurance,
        capability,
        audience: requester.audience,
    });
    if decision == Decision::Allow {
        Ok(())
    } else {
        Err(ScheduleError::Forbidden(format!(
            "acl.toml does not grant {capability}"
        )))
    }
}
