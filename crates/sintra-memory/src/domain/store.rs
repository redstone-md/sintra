//! The storage port.

use crate::domain::fact::{Fact, FactId, NewFact};
use crate::domain::profile::Profile;
use async_trait::async_trait;
use serde::Serialize;
use sintra_shared::{DomainError, PrincipalId};

/// A person who has something stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersonSummary {
    /// The principal id.
    pub id: PrincipalId,
    /// Stored facts.
    pub facts: usize,
    /// Whether a profile field is set.
    pub has_profile: bool,
}

/// Facts and profiles by person. Every call names the person, so an
/// adapter never mixes two people's records.
#[async_trait]
pub trait MemoryStore: Send + Sync {
    /// The person's facts, oldest first.
    async fn facts(&self, person: &PrincipalId) -> Result<Vec<Fact>, DomainError>;

    /// Up to `limit` facts matching any of `terms` (prefixes from
    /// [`search_terms`](crate::search_terms)), best match first.
    async fn search(
        &self,
        person: &PrincipalId,
        terms: &[String],
        limit: usize,
    ) -> Result<Vec<Fact>, DomainError>;

    /// Stores a new fact.
    async fn insert(&self, person: &PrincipalId, fact: &NewFact) -> Result<Fact, DomainError>;

    /// Replaces the key, text, source and pin of fact `id`; its creation
    /// time stays. `None` when the person has no such fact.
    async fn update(
        &self,
        person: &PrincipalId,
        id: FactId,
        fact: &NewFact,
    ) -> Result<Option<Fact>, DomainError>;

    /// Deletes fact `id`; `false` when the person has no such fact.
    async fn remove(&self, person: &PrincipalId, id: FactId) -> Result<bool, DomainError>;

    /// The person's profile; empty when nothing is set.
    async fn profile(&self, person: &PrincipalId) -> Result<Profile, DomainError>;

    /// Replaces the person's profile; an empty one is deleted.
    async fn save_profile(
        &self,
        person: &PrincipalId,
        profile: &Profile,
    ) -> Result<(), DomainError>;

    /// Everyone with a fact or a profile, by id.
    async fn people(&self) -> Result<Vec<PersonSummary>, DomainError>;
}
