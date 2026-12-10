//! Remember, recall and forget facts, and edit profiles, for one person at
//! a time.

use crate::application::settings::MemorySettings;
use crate::domain::fact::{Fact, FactSource, NewFact, normalize_key};
use crate::domain::profile::{Profile, ProfileField};
use crate::domain::selector::Selector;
use crate::domain::store::{MemoryStore, PersonSummary};
use crate::domain::terms::{same_statement, search_terms};
use sintra_shared::{DomainError, PrincipalId};
use std::sync::Arc;

/// A person's time zone from elsewhere, such as `people[].timezone` in
/// `acl.toml`; used when their profile sets none.
pub type TimezoneFallback = Arc<dyn Fn(&PrincipalId) -> Option<String> + Send + Sync>;

/// What [`MemoryService::remember`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Remembered {
    /// A new fact.
    Added(Fact),
    /// An earlier fact with the same key or wording now says this.
    Updated(Fact),
    /// The key named a profile field, which now holds the value.
    Profile(ProfileField, String),
}

/// The memory use cases over a store.
pub struct MemoryService {
    pub(crate) store: Arc<dyn MemoryStore>,
    settings: Arc<dyn MemorySettings>,
    timezones: Option<TimezoneFallback>,
}

impl MemoryService {
    /// Creates the service.
    pub fn new(store: Arc<dyn MemoryStore>, settings: Arc<dyn MemorySettings>) -> Self {
        Self {
            store,
            settings,
            timezones: None,
        }
    }

    /// Uses `fallback` for people whose profile sets no time zone.
    pub fn with_timezone_fallback(mut self, fallback: TimezoneFallback) -> Self {
        self.timezones = Some(fallback);
        self
    }

    /// The live settings.
    pub fn settings(&self) -> &Arc<dyn MemorySettings> {
        &self.settings
    }

    /// Stores `text` about `person`. A key that names a profile field
    /// (`home_city`, `timezone`, ...) sets that field instead. A fact with
    /// the same key or nearly the same wording is updated, not repeated.
    pub async fn remember(
        &self,
        person: &PrincipalId,
        text: &str,
        key: Option<&str>,
        source: FactSource,
    ) -> Result<Remembered, DomainError> {
        let config = self.settings.memory();
        if source == FactSource::Inferred && !config.auto_remember {
            return Err(DomainError::invalid(
                "not stored: memory.auto_remember is off, so only facts the person asks \
                 to remember are kept",
            ));
        }
        if let Some(field) = key.and_then(ProfileField::parse) {
            let mut profile = self.store.profile(person).await?;
            profile.set(field, Some(text))?;
            self.store.save_profile(person, &profile).await?;
            let value = profile.get(field).unwrap_or_default();
            return Ok(Remembered::Profile(field, value));
        }
        let mut fact = NewFact::new(text, key, source)?;
        let facts = self.store.facts(person).await?;
        let earlier = facts.iter().find(|f| match (&fact.key, &f.key) {
            (Some(new), Some(old)) => new == old,
            _ => same_statement(&f.text, &fact.text),
        });
        if let Some(earlier) = earlier {
            fact.pinned = earlier.pinned;
            // An explicit statement is never downgraded by an inferred one.
            if earlier.source == FactSource::Explicit {
                fact.source = FactSource::Explicit;
            }
            let updated = self.store.update(person, earlier.id, &fact).await?;
            return updated
                .map(Remembered::Updated)
                .ok_or_else(|| DomainError::unavailable("the fact changed meanwhile: try again"));
        }
        if facts.len() >= config.max_facts_per_person {
            let oldest_inferred = facts
                .iter()
                .filter(|f| f.source == FactSource::Inferred && !f.pinned)
                .min_by_key(|f| f.updated_at);
            match oldest_inferred {
                Some(old) => {
                    self.store.remove(person, old.id).await?;
                }
                None => {
                    return Err(DomainError::invalid(
                        "memory is full: forget something first",
                    ));
                }
            }
        }
        Ok(Remembered::Added(self.store.insert(person, &fact).await?))
    }

    /// Up to `limit` facts that match `query`, best first; the latest facts
    /// when the query has no meaningful words.
    pub async fn recall(
        &self,
        person: &PrincipalId,
        query: &str,
        limit: usize,
    ) -> Result<Vec<Fact>, DomainError> {
        let terms = search_terms(query);
        if terms.is_empty() {
            let mut facts = self.store.facts(person).await?;
            facts.reverse();
            facts.truncate(limit);
            return Ok(facts);
        }
        self.store.search(person, &terms, limit).await
    }

    /// The person's facts, oldest first, as `/memory` numbers them.
    pub async fn list(&self, person: &PrincipalId) -> Result<Vec<Fact>, DomainError> {
        self.store.facts(person).await
    }

    /// Deletes the fact `selector` names and returns its text; a profile key
    /// clears that field instead.
    pub async fn forget(
        &self,
        person: &PrincipalId,
        selector: &Selector,
    ) -> Result<String, DomainError> {
        if let Selector::Key(key) = selector
            && let Some(field) = ProfileField::parse(key)
        {
            let mut profile = self.store.profile(person).await?;
            let old = profile.get(field);
            profile.set(field, None)?;
            self.store.save_profile(person, &profile).await?;
            return old.ok_or_else(|| DomainError::invalid(format!("{} is not set", field.name())));
        }
        let facts = self.store.facts(person).await?;
        let fact = match selector {
            Selector::Id(id) => facts.iter().find(|f| f.id == *id),
            Selector::Number(n) => n.checked_sub(1).and_then(|i| facts.get(i)),
            Selector::Key(key) => {
                let key = normalize_key(key)?;
                facts.iter().find(|f| f.key.is_some() && f.key == key)
            }
            Selector::Query(query) => self
                .only_match(person, query)
                .await?
                .and_then(|id| facts.iter().find(|f| f.id == id)),
        }
        .ok_or_else(|| DomainError::invalid("no remembered fact matches"))?;
        self.store.remove(person, fact.id).await?;
        Ok(fact.text.clone())
    }

    /// The id of the one fact that matches `query` best, refusing a tie.
    async fn only_match(
        &self,
        person: &PrincipalId,
        query: &str,
    ) -> Result<Option<i64>, DomainError> {
        let found = self.recall(person, query, 2).await?;
        let terms = search_terms(query);
        let score = |f: &Fact| crate::domain::terms::score(&f.text, &terms);
        match found.as_slice() {
            [] => Ok(None),
            [one] => Ok(Some(one.id)),
            [first, second, ..] if score(first) > score(second) => Ok(Some(first.id)),
            _ => Err(DomainError::invalid(
                "several facts match: name it more precisely or by its number",
            )),
        }
    }

    /// Pins or unpins fact `id`; pinned facts always go into the prompt.
    pub async fn pin(
        &self,
        person: &PrincipalId,
        id: i64,
        pinned: bool,
    ) -> Result<Fact, DomainError> {
        let facts = self.store.facts(person).await?;
        let fact = facts
            .iter()
            .find(|f| f.id == id)
            .ok_or_else(|| DomainError::invalid("no such fact"))?;
        let changed = NewFact {
            key: fact.key.clone(),
            text: fact.text.clone(),
            source: fact.source,
            pinned,
        };
        self.store
            .update(person, id, &changed)
            .await?
            .ok_or_else(|| DomainError::invalid("no such fact"))
    }

    /// The person's profile as stored.
    pub async fn profile(&self, person: &PrincipalId) -> Result<Profile, DomainError> {
        self.store.profile(person).await
    }

    /// The profile with the fallback time zone filled in, for tools.
    pub async fn effective_profile(&self, person: &PrincipalId) -> Profile {
        let mut profile = match self.store.profile(person).await {
            Ok(profile) => profile,
            Err(error) => {
                tracing::warn!(%error, "cannot read a profile");
                Profile::default()
            }
        };
        if profile.timezone.is_none() {
            profile.timezone = self.timezones.as_ref().and_then(|lookup| lookup(person));
        }
        profile
    }

    /// Sets one profile field; `None` clears it.
    pub async fn set_profile(
        &self,
        person: &PrincipalId,
        field: ProfileField,
        value: Option<&str>,
    ) -> Result<Profile, DomainError> {
        let mut profile = self.store.profile(person).await?;
        profile.set(field, value)?;
        self.store.save_profile(person, &profile).await?;
        Ok(profile)
    }

    /// Replaces the whole profile, as the dashboard edits it.
    pub async fn replace_profile(
        &self,
        person: &PrincipalId,
        profile: &Profile,
    ) -> Result<(), DomainError> {
        profile.validate()?;
        self.store.save_profile(person, profile).await
    }

    /// Everyone with something stored.
    pub async fn people(&self) -> Result<Vec<PersonSummary>, DomainError> {
        self.store.people().await
    }
}
