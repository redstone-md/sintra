//! A remembered fact about a person.

use crate::domain::sensitive::refuse_sensitive;
use serde::{Deserialize, Serialize};
use sintra_shared::DomainError;

/// Storage id of a fact, unique across people.
pub type FactId = i64;

/// How the fact was learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FactSource {
    /// The person asked to remember it, or the owner entered it.
    Explicit,
    /// The model noticed a stable fact the person stated about themselves.
    Inferred,
}

impl FactSource {
    /// The stored name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Explicit => "explicit",
            Self::Inferred => "inferred",
        }
    }

    /// Parses a stored name; anything unknown counts as inferred.
    pub fn parse(name: &str) -> Self {
        match name {
            "explicit" => Self::Explicit,
            _ => Self::Inferred,
        }
    }
}

/// A stored fact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fact {
    /// Storage id.
    pub id: FactId,
    /// Optional key, such as `birthday` or `likes`; one fact per key.
    pub key: Option<String>,
    /// The fact as a short statement: "Allergic to nuts".
    pub text: String,
    /// How it was learned.
    pub source: FactSource,
    /// Pinned facts always go into the prompt.
    pub pinned: bool,
    /// Milliseconds since the Unix epoch.
    pub created_at: i64,
    /// Milliseconds since the Unix epoch.
    pub updated_at: i64,
}

/// A fact to store, validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewFact {
    /// Normalized key.
    pub key: Option<String>,
    /// Trimmed text.
    pub text: String,
    /// How it was learned.
    pub source: FactSource,
    /// Whether it always goes into the prompt.
    pub pinned: bool,
}

impl NewFact {
    /// Longest fact, in characters: memory holds statements, not documents.
    pub const MAX_TEXT: usize = 300;
    /// Longest key, in characters.
    pub const MAX_KEY: usize = 40;

    /// Checks the text and the key and refuses secrets.
    pub fn new(text: &str, key: Option<&str>, source: FactSource) -> Result<Self, DomainError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(DomainError::invalid("the fact is empty"));
        }
        if text.chars().count() > Self::MAX_TEXT {
            return Err(DomainError::invalid(format!(
                "the fact is longer than {} characters: shorten it",
                Self::MAX_TEXT
            )));
        }
        refuse_sensitive(text)?;
        let key = key.map(normalize_key).transpose()?.flatten();
        Ok(Self {
            key,
            text: text.to_owned(),
            source,
            pinned: false,
        })
    }
}

/// Lowercase `snake_case` key; blank means none.
pub fn normalize_key(key: &str) -> Result<Option<String>, DomainError> {
    let key: String = key
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c == ' ' || c == '-' { '_' } else { c })
        .collect();
    if key.is_empty() {
        return Ok(None);
    }
    let valid = key.chars().count() <= NewFact::MAX_KEY
        && key.chars().all(|c| c.is_alphanumeric() || c == '_');
    if valid {
        Ok(Some(key))
    } else {
        Err(DomainError::invalid(
            "a key is one short word or snake_case name, such as birthday",
        ))
    }
}
