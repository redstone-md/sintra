//! The access policy loaded from `acl.toml`.

use crate::domain::assurance::Assurance;
use crate::domain::request::{AccessRequest, Decision};
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::Deserialize;

/// Who must confirm a call that a rule allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confirm {
    /// Nobody: run immediately.
    #[default]
    None,
    /// The caller, in the same conversation.
    Inline,
    /// The owner, in a direct message.
    Owner,
}

/// A rule as written in `acl.toml`.
#[derive(Debug, Clone, Deserialize)]
struct RawRule {
    roles: Vec<String>,
    allow: Vec<String>,
    #[serde(default = "default_min_assurance")]
    min_assurance: Assurance,
    #[serde(default)]
    confirm: Confirm,
    max_audience: Option<usize>,
}

fn default_min_assurance() -> Assurance {
    Assurance::Room
}

#[derive(Debug, Deserialize)]
struct RawPolicy {
    #[serde(default)]
    rules: Vec<RawRule>,
}

/// Error raised when `acl.toml` is malformed.
#[derive(Debug, thiserror::Error)]
pub enum PolicyError {
    /// The file is not valid TOML or does not match the schema.
    #[error("invalid acl policy: {0}")]
    Parse(String),
    /// A capability pattern is not a valid glob.
    #[error("invalid capability pattern {pattern:?}: {reason}")]
    Pattern {
        /// The offending pattern.
        pattern: String,
        /// Why it was rejected.
        reason: String,
    },
}

/// One compiled rule: roles × capability globs × conditions.
#[derive(Debug, Clone)]
pub struct Rule {
    roles: Vec<String>,
    allow: GlobSet,
    min_assurance: Assurance,
    confirm: Confirm,
    max_audience: Option<usize>,
}

impl Rule {
    fn compile(raw: RawRule) -> Result<Self, PolicyError> {
        let mut builder = GlobSetBuilder::new();
        for pattern in &raw.allow {
            let glob = Glob::new(pattern).map_err(|e| PolicyError::Pattern {
                pattern: pattern.clone(),
                reason: e.to_string(),
            })?;
            builder.add(glob);
        }
        let allow = builder
            .build()
            .map_err(|e| PolicyError::Parse(e.to_string()))?;
        Ok(Self {
            roles: raw.roles,
            allow,
            min_assurance: raw.min_assurance,
            confirm: raw.confirm,
            max_audience: raw.max_audience,
        })
    }

    fn matches(&self, request: &AccessRequest<'_>) -> bool {
        self.roles
            .iter()
            .any(|role| request.principal.has_role(role))
            && self.allow.is_match(request.capability)
    }

    fn decide(&self, request: &AccessRequest<'_>) -> Decision {
        if self.max_audience.is_some_and(|max| request.audience > max) {
            return Decision::Deny;
        }
        if request.assurance < self.min_assurance {
            return Decision::ConfirmOwner;
        }
        match self.confirm {
            Confirm::None => Decision::Allow,
            Confirm::Inline => Decision::ConfirmInline,
            Confirm::Owner => Decision::ConfirmOwner,
        }
    }
}

/// Ordered rules; the first rule that matches decides, and no match means deny.
#[derive(Debug, Clone, Default)]
pub struct AclPolicy {
    rules: Vec<Rule>,
}

impl AclPolicy {
    /// Parses and compiles a policy from TOML text.
    pub fn from_toml(text: &str) -> Result<Self, PolicyError> {
        let raw: RawPolicy = toml::from_str(text).map_err(|e| PolicyError::Parse(e.to_string()))?;
        let rules = raw
            .rules
            .into_iter()
            .map(Rule::compile)
            .collect::<Result<_, _>>()?;
        Ok(Self { rules })
    }

    /// Decides a request. Deny by default.
    pub fn decide(&self, request: &AccessRequest<'_>) -> Decision {
        self.rules
            .iter()
            .find(|rule| rule.matches(request))
            .map_or(Decision::Deny, |rule| rule.decide(request))
    }
}
