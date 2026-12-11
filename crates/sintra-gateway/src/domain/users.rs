//! Bodies of the `/users` endpoints: people, guests and role rules of
//! `acl.toml`.

use serde::{Deserialize, Serialize};
use sintra_identity::{GuestsEntry, PersonEntry, RuleEntry};

/// `GET /users`.
#[derive(Debug, Clone, Serialize)]
pub struct UsersDto {
    /// Where `acl.toml` is.
    pub path: String,
    /// Whether the file exists; the first save creates it.
    pub exists: bool,
    /// People in file order.
    pub people: Vec<PersonEntry>,
    /// Roles of unknown senders; `None` ignores them.
    pub guests: Option<GuestsEntry>,
    /// Every role the file names.
    pub roles: Vec<String>,
    /// Unlisted accounts that wrote recently, latest first.
    pub unknown: Vec<UnknownDto>,
}

/// An account `acl.toml` does not list.
#[derive(Debug, Clone, Serialize)]
pub struct UnknownDto {
    /// `<channel>:<user id>`.
    pub account: String,
    /// The channel.
    pub channel: String,
    /// The display name the platform reported.
    pub name: String,
    /// First ignored message, RFC 3339.
    pub first_seen: String,
    /// Latest ignored message, RFC 3339.
    pub last_seen: String,
    /// Messages ignored.
    pub messages: u32,
}

/// `PUT /users/roles`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RulesRequest {
    /// The rules in the order they are tried.
    pub rules: Vec<RuleEntry>,
}

/// `GET /users/roles`.
#[derive(Debug, Clone, Serialize)]
pub struct RolesDto {
    /// The rules in the order they are tried.
    pub rules: Vec<RuleEntry>,
    /// Each role with the tools it gets.
    pub roles: Vec<RoleDto>,
    /// Built-in tools and other capabilities a rule can name.
    pub capabilities: Vec<CapabilityDto>,
}

/// A role and what it may use.
#[derive(Debug, Clone, Serialize)]
pub struct RoleDto {
    /// The role name.
    pub name: String,
    /// Ids of the people holding it.
    pub people: Vec<String>,
    /// Whether guests get it.
    pub guests: bool,
    /// The decision for each capability, for a verified account in a
    /// private chat.
    pub access: Vec<AccessDto>,
}

/// The gate's decision for one capability.
#[derive(Debug, Clone, Serialize)]
pub struct AccessDto {
    /// The capability.
    pub capability: String,
    /// `allow`, `confirm` or `deny`.
    pub decision: &'static str,
}

/// Something a rule can allow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CapabilityDto {
    /// Tool name, or the capability itself for non-tool grants.
    pub name: String,
    /// What `allow` must match.
    pub capability: String,
}
