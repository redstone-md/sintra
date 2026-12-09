//! The gate every tool call passes before it runs.

use crate::domain::policy::AclPolicy;
use crate::domain::request::{AccessRequest, Decision};
use std::sync::{Arc, RwLock};

/// Checks tool calls against the current policy. The policy can be swapped at
/// runtime when `acl.toml` changes.
#[derive(Debug, Clone, Default)]
pub struct ToolGate {
    policy: Arc<RwLock<AclPolicy>>,
}

impl ToolGate {
    /// Creates a gate with an initial policy.
    pub fn new(policy: AclPolicy) -> Self {
        Self {
            policy: Arc::new(RwLock::new(policy)),
        }
    }

    /// Replaces the policy, for hot reload.
    pub fn reload(&self, policy: AclPolicy) {
        // A poisoned lock only means a reader panicked; the policy value itself is intact.
        *self.policy.write().unwrap_or_else(|e| e.into_inner()) = policy;
    }

    /// Decides whether the call may run.
    pub fn check(&self, request: &AccessRequest<'_>) -> Decision {
        self.policy
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .decide(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{assurance::Assurance, principal::Principal, principal::Role};
    use sintra_shared::{Locale, PrincipalId};

    const POLICY: &str = r#"
        [[rules]]
        roles = ["owner"]
        allow = ["*"]

        [[rules]]
        roles = ["member"]
        allow = ["media.*"]

        [[rules]]
        roles = ["member"]
        allow = ["memory.read_private"]
        max_audience = 1

        [[rules]]
        roles = ["member"]
        allow = ["mcp.*"]
        min_assurance = "account"
        confirm = "inline"
    "#;

    fn member() -> Principal {
        Principal {
            id: PrincipalId::new("alice"),
            roles: vec![Role::new("member")],
            locale: Locale::Ru,
        }
    }

    fn ask(gate: &ToolGate, p: &Principal, a: Assurance, cap: &str, audience: usize) -> Decision {
        gate.check(&AccessRequest {
            principal: p,
            assurance: a,
            capability: cap,
            audience,
        })
    }

    #[test]
    fn unlisted_capability_is_denied() {
        let gate = ToolGate::new(AclPolicy::from_toml(POLICY).unwrap());
        assert_eq!(
            ask(&gate, &member(), Assurance::Account, "shell.exec", 1),
            Decision::Deny
        );
        assert_eq!(
            ask(&gate, &member(), Assurance::Room, "media.play", 3),
            Decision::Allow
        );
    }

    #[test]
    fn private_data_is_withheld_from_a_shared_room() {
        let gate = ToolGate::new(AclPolicy::from_toml(POLICY).unwrap());
        let p = member();
        assert_eq!(
            ask(&gate, &p, Assurance::Account, "memory.read_private", 1),
            Decision::Allow
        );
        assert_eq!(
            ask(&gate, &p, Assurance::Account, "memory.read_private", 4),
            Decision::Deny
        );
    }

    #[test]
    fn weak_identity_escalates_to_the_owner() {
        let gate = ToolGate::new(AclPolicy::from_toml(POLICY).unwrap());
        let p = member();
        assert_eq!(
            ask(&gate, &p, Assurance::Account, "mcp.github.issue", 1),
            Decision::ConfirmInline
        );
        assert_eq!(
            ask(&gate, &p, Assurance::Room, "mcp.github.issue", 1),
            Decision::ConfirmOwner
        );
    }
}
