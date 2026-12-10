//! A [`MemoryStore`] in process memory: for tests and for runs without
//! `sintra.db`. Records are lost on exit.

use crate::domain::fact::{Fact, FactId, NewFact};
use crate::domain::profile::Profile;
use crate::domain::store::{MemoryStore, PersonSummary};
use crate::domain::terms::score;
use async_trait::async_trait;
use sintra_shared::{DomainError, PrincipalId};
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Default)]
struct Records {
    next_id: FactId,
    facts: BTreeMap<PrincipalId, Vec<Fact>>,
    profiles: BTreeMap<PrincipalId, Profile>,
}

/// Facts and profiles in a map.
#[derive(Default)]
pub struct InMemoryStore {
    records: Mutex<Records>,
}

impl InMemoryStore {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    fn with<T>(&self, work: impl FnOnce(&mut Records) -> T) -> T {
        work(&mut self.records.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

#[async_trait]
impl MemoryStore for InMemoryStore {
    async fn facts(&self, person: &PrincipalId) -> Result<Vec<Fact>, DomainError> {
        Ok(self.with(|r| r.facts.get(person).cloned().unwrap_or_default()))
    }

    async fn search(
        &self,
        person: &PrincipalId,
        terms: &[String],
        limit: usize,
    ) -> Result<Vec<Fact>, DomainError> {
        let facts = self.facts(person).await?;
        let mut scored: Vec<(usize, Fact)> = facts
            .into_iter()
            .map(|fact| (score(&fact.text, terms), fact))
            .filter(|(score, _)| *score > 0)
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.updated_at.cmp(&a.1.updated_at)));
        Ok(scored.into_iter().take(limit).map(|(_, f)| f).collect())
    }

    async fn insert(&self, person: &PrincipalId, fact: &NewFact) -> Result<Fact, DomainError> {
        Ok(self.with(|r| {
            r.next_id += 1;
            let at = now();
            let stored = Fact {
                id: r.next_id,
                key: fact.key.clone(),
                text: fact.text.clone(),
                source: fact.source,
                pinned: fact.pinned,
                created_at: at,
                updated_at: at,
            };
            r.facts
                .entry(person.clone())
                .or_default()
                .push(stored.clone());
            stored
        }))
    }

    async fn update(
        &self,
        person: &PrincipalId,
        id: FactId,
        fact: &NewFact,
    ) -> Result<Option<Fact>, DomainError> {
        Ok(self.with(|r| {
            let stored = r.facts.get_mut(person)?.iter_mut().find(|f| f.id == id)?;
            stored.key = fact.key.clone();
            stored.text = fact.text.clone();
            stored.source = fact.source;
            stored.pinned = fact.pinned;
            stored.updated_at = now();
            Some(stored.clone())
        }))
    }

    async fn remove(&self, person: &PrincipalId, id: FactId) -> Result<bool, DomainError> {
        Ok(self.with(|r| {
            let Some(facts) = r.facts.get_mut(person) else {
                return false;
            };
            let before = facts.len();
            facts.retain(|f| f.id != id);
            facts.len() != before
        }))
    }

    async fn profile(&self, person: &PrincipalId) -> Result<Profile, DomainError> {
        Ok(self.with(|r| r.profiles.get(person).cloned().unwrap_or_default()))
    }

    async fn save_profile(
        &self,
        person: &PrincipalId,
        profile: &Profile,
    ) -> Result<(), DomainError> {
        self.with(|r| {
            if profile.is_empty() {
                r.profiles.remove(person);
            } else {
                r.profiles.insert(person.clone(), profile.clone());
            }
        });
        Ok(())
    }

    async fn people(&self) -> Result<Vec<PersonSummary>, DomainError> {
        Ok(self.with(|r| {
            let mut ids: Vec<&PrincipalId> = r.facts.keys().chain(r.profiles.keys()).collect();
            ids.sort();
            ids.dedup();
            ids.into_iter()
                .map(|id| PersonSummary {
                    id: id.clone(),
                    facts: r.facts.get(id).map_or(0, Vec::len),
                    has_profile: r.profiles.contains_key(id),
                })
                .filter(|p| p.facts > 0 || p.has_profile)
                .collect()
        }))
    }
}
