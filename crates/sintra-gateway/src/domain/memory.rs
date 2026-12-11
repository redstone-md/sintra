//! The `/memory` requests and responses.

use serde::{Deserialize, Serialize};
use sintra_memory::{Fact, Profile};

/// Everyone the dashboard can edit memory for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PeopleDto {
    /// Whether `[memory] enabled` is on.
    pub enabled: bool,
    /// People listed in `acl.toml` and anyone with something stored.
    pub people: Vec<PersonDto>,
}

/// One person in the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersonDto {
    /// The principal id: an `acl.toml` person id or a guest id.
    pub id: String,
    /// The display name `acl.toml` sets.
    pub name: Option<String>,
    /// Stored facts.
    pub facts: usize,
    /// Whether a profile field is set.
    pub has_profile: bool,
    /// Whether `acl.toml` lists the person.
    pub listed: bool,
}

/// One person's memory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersonMemoryDto {
    /// The principal id.
    pub id: String,
    /// The profile as stored.
    pub profile: Profile,
    /// The time zone `acl.toml` sets, used when the profile sets none.
    pub acl_timezone: Option<String>,
    /// Facts, oldest first.
    pub facts: Vec<Fact>,
}

/// `POST /memory/people/{id}/facts`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewFactRequest {
    /// The fact.
    pub text: String,
    /// Optional key.
    #[serde(default)]
    pub key: Option<String>,
}

/// `PUT /memory/people/{id}/facts/{fact}`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinRequest {
    /// Whether the fact always goes into the prompt.
    pub pinned: bool,
}
