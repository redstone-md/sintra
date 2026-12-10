//! Tabs: their short ids, who owns them and how they are shown.

use serde::Serialize;
use std::fmt;

/// A tab's short id, such as `t3`, easy for the model to repeat.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct TabId(String);

impl TabId {
    /// The id of the `n`th tab opened.
    pub fn numbered(n: u64) -> Self {
        Self(format!("t{n}"))
    }

    /// An id as a caller wrote it; unknown ids simply match no tab.
    pub fn parse(text: &str) -> Self {
        Self(text.trim().to_ascii_lowercase())
    }

    /// The id as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TabId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Who a tab belongs to: a conversation such as `discord:123`, or a person
/// when the turn has no conversation. Two rooms never act on each other's
/// tabs.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct TabOwner(String);

impl TabOwner {
    /// An owner key.
    pub fn new(key: impl Into<String>) -> Self {
        Self(key.into())
    }

    /// The tabs the dashboard opens.
    pub fn dashboard() -> Self {
        Self::new("dashboard")
    }
}

impl fmt::Display for TabOwner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Who asks: an owner reaches only its own tabs; the dashboard and the
/// watches reach every tab.
#[derive(Debug, Clone, Copy)]
pub enum Access<'a> {
    /// One conversation or person.
    Owner(&'a TabOwner),
    /// The gateway owner and watches that were checked when made.
    Any,
}

impl Access<'_> {
    /// Whether a tab of `owner` is reachable.
    pub fn reaches(&self, owner: &TabOwner) -> bool {
        match self {
            Self::Owner(me) => *me == owner,
            Self::Any => true,
        }
    }
}

/// A tab as the model and the dashboard see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TabView {
    /// The tab id.
    pub id: TabId,
    /// Whose tab it is.
    pub owner: TabOwner,
    /// The page title.
    pub title: String,
    /// The page address.
    pub url: String,
    /// Seconds since anyone used it.
    pub idle_seconds: u64,
}
