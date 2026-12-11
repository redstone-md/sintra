//! The access policy loaded from `acl.toml`.

use crate::domain::acl_file::{AclFile, RuleEntry};
use crate::domain::assurance::Assurance;
use crate::domain::error::PolicyError;
use crate::domain::request::{AccessRequest, Decision};
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Serialize};

/// Who must confirm a call that a rule allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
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
    fn compile(raw: RuleEntry) -> Result<Self, PolicyError> {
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

/// Rules of [`AclPolicy::owner_only`], also written into a new `acl.toml`.
pub const OWNER_ONLY: &str = "[[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n";

/// Ordered rules; the first rule that matches decides, and no match means deny.
#[derive(Debug, Clone, Default)]
pub struct AclPolicy {
    rules: Vec<Rule>,
}

impl AclPolicy {
    /// Parses and compiles the rules of an `acl.toml`. People and guests are
    /// parsed too, so a malformed file is rejected whole; use
    /// [`Acl`](crate::Acl) to keep them.
    pub fn from_toml(text: &str) -> Result<Self, PolicyError> {
        crate::Acl::from_toml(text).map(|acl| acl.policy)
    }

    /// Compiles parsed rules in order.
    pub(crate) fn compile(rules: Vec<RuleEntry>) -> Result<Self, PolicyError> {
        let rules = rules
            .into_iter()
            .map(Rule::compile)
            .collect::<Result<_, _>>()?;
        Ok(Self { rules })
    }

    /// Only the owner may use tools: the policy when `acl.toml` is missing.
    pub fn owner_only() -> Self {
        let raw = AclFile::parse(OWNER_ONLY).unwrap_or_default();
        Self::compile(raw.rules).unwrap_or_default()
    }

    /// Decides a request. Deny by default.
    pub fn decide(&self, request: &AccessRequest<'_>) -> Decision {
        self.rules
            .iter()
            .find(|rule| rule.matches(request))
            .map_or(Decision::Deny, |rule| rule.decide(request))
    }
}
