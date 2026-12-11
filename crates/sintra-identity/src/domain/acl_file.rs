//! The shape of `acl.toml` before validation. The same entries are what the
//! dashboard reads and sends, so the file and the API cannot drift apart.

use crate::domain::assurance::Assurance;
use crate::domain::error::PolicyError;
use crate::domain::policy::Confirm;
use serde::{Deserialize, Serialize};
use sintra_shared::Locale;

/// The whole file: people, the guest fallback and ordered rules.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AclFile {
    /// `[[people]]`, in file order.
    #[serde(default)]
    pub people: Vec<PersonEntry>,
    /// `[guests]`; `None` ignores unknown senders.
    pub guests: Option<GuestsEntry>,
    /// `[[rules]]`, in the order they are tried.
    #[serde(default)]
    pub rules: Vec<RuleEntry>,
}

/// One `[[people]]` entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonEntry {
    /// Stable id, such as `alex`; memory and reminders are kept under it.
    pub id: String,
    /// Name shown on the dashboard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Granted roles.
    #[serde(default)]
    pub roles: Vec<String>,
    /// Reply language; `None` follows each message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
    /// IANA time zone for reminders and alarms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Accounts as `<channel>:<user id>`.
    #[serde(default)]
    pub accounts: Vec<String>,
}

/// The `[guests]` table: roles for senders no person entry lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuestsEntry {
    /// Roles every guest gets.
    pub roles: Vec<String>,
}

/// One `[[rules]]` entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleEntry {
    /// Roles the rule applies to.
    pub roles: Vec<String>,
    /// Capability globs, such as `web.*`.
    pub allow: Vec<String>,
    /// Weakest identity that runs without the owner's confirmation.
    #[serde(default = "default_min_assurance")]
    pub min_assurance: Assurance,
    /// Who confirms an allowed call.
    #[serde(default)]
    pub confirm: Confirm,
    /// Deny when more people would read or hear the answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_audience: Option<usize>,
}

/// The default of `min_assurance`: a room is enough.
pub fn default_min_assurance() -> Assurance {
    Assurance::Room
}

impl AclFile {
    /// Parses the TOML text without validating the values.
    pub fn parse(text: &str) -> Result<Self, PolicyError> {
        toml::from_str(text).map_err(|e| PolicyError::Parse(e.to_string()))
    }

    /// Every role the file names, sorted.
    pub fn roles(&self) -> Vec<String> {
        let people = self.people.iter().flat_map(|p| &p.roles);
        let guests = self.guests.iter().flat_map(|g| &g.roles);
        let rules = self.rules.iter().flat_map(|r| &r.roles);
        let mut names: Vec<String> = people.chain(guests).chain(rules).cloned().collect();
        names.sort();
        names.dedup();
        names
    }
}
