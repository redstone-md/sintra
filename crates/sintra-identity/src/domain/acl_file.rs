//! The shape of `acl.toml` before validation.

use crate::domain::assurance::Assurance;
use crate::domain::error::PolicyError;
use crate::domain::policy::Confirm;
use serde::Deserialize;
use sintra_shared::Locale;

/// The whole file: people, the guest fallback and ordered rules.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawAcl {
    #[serde(default)]
    pub people: Vec<RawPerson>,
    pub guests: Option<RawGuests>,
    #[serde(default)]
    pub rules: Vec<RawRule>,
}

/// One `[[people]]` entry.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawPerson {
    pub id: String,
    pub name: Option<String>,
    #[serde(default)]
    pub roles: Vec<String>,
    pub locale: Option<Locale>,
    pub timezone: Option<String>,
    #[serde(default)]
    pub accounts: Vec<String>,
}

/// The `[guests]` table: roles for senders no person entry lists.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawGuests {
    pub roles: Vec<String>,
}

/// One `[[rules]]` entry.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawRule {
    pub roles: Vec<String>,
    pub allow: Vec<String>,
    #[serde(default = "default_min_assurance")]
    pub min_assurance: Assurance,
    #[serde(default)]
    pub confirm: Confirm,
    pub max_audience: Option<usize>,
}

fn default_min_assurance() -> Assurance {
    Assurance::Room
}

impl RawAcl {
    /// Parses the TOML text without validating the values.
    pub fn parse(text: &str) -> Result<Self, PolicyError> {
        toml::from_str(text).map_err(|e| PolicyError::Parse(e.to_string()))
    }
}
