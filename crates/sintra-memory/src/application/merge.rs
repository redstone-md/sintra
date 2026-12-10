//! Moves a person's memory to another id, for records kept under a
//! placeholder before the person was known.

use crate::application::service::MemoryService;
use crate::domain::fact::NewFact;
use crate::domain::profile::{Profile, ProfileField};
use crate::domain::terms::same_statement;
use sintra_shared::{DomainError, PrincipalId};

impl MemoryService {
    /// Moves every fact and profile field of `from` to `to` and leaves
    /// `from` empty; returns how many facts moved. What `to` already has
    /// wins: a fact with the same key or wording and a set profile field
    /// stay, and the copy from `from` is dropped. Running it again moves
    /// nothing.
    pub async fn adopt(&self, from: &PrincipalId, to: &PrincipalId) -> Result<usize, DomainError> {
        if from == to {
            return Ok(0);
        }
        let mut kept = self.store.facts(to).await?;
        let mut moved = 0;
        for fact in self.store.facts(from).await? {
            let repeated = kept.iter().any(|k| {
                (fact.key.is_some() && k.key == fact.key)
                    || (fact.key.is_none() && same_statement(&k.text, &fact.text))
            });
            if !repeated {
                let copy = NewFact {
                    key: fact.key.clone(),
                    text: fact.text.clone(),
                    source: fact.source,
                    pinned: fact.pinned,
                };
                kept.push(self.store.insert(to, &copy).await?);
                moved += 1;
            }
            self.store.remove(from, fact.id).await?;
        }
        let legacy = self.store.profile(from).await?;
        if !legacy.is_empty() {
            let mut profile = self.store.profile(to).await?;
            for field in ProfileField::ALL {
                if profile.get(field).is_none() {
                    profile.set(field, legacy.get(field).as_deref())?;
                }
            }
            self.store.save_profile(to, &profile).await?;
            self.store.save_profile(from, &Profile::default()).await?;
        }
        Ok(moved)
    }
}
