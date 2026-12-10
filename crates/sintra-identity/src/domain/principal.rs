//! A resolved identity.

use serde::{Deserialize, Serialize};
use sintra_shared::{Locale, PrincipalId};

/// The role of the person who runs Sintra: the dashboard and `sintra chat`
/// act as them.
pub const OWNER_ROLE: &str = "owner";

/// A role name from `acl.toml`, such as `owner`, `member` or `guest`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Role(String);

impl Role {
    /// Wraps a role name.
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    /// The role name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A person or device after identity resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Principal {
    /// Stable id across channels.
    pub id: PrincipalId,
    /// Roles granted in `acl.toml`.
    pub roles: Vec<Role>,
    /// Preferred reply language.
    pub locale: Locale,
}

impl Principal {
    /// Whether the principal holds the role.
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r.as_str() == role)
    }

    /// Whether the principal holds [`OWNER_ROLE`].
    pub fn is_owner(&self) -> bool {
        self.has_role(OWNER_ROLE)
    }
}
