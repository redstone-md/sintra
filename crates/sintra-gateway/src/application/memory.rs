//! The dashboard's view of long-term memory: every person's facts and
//! profile, editable by the owner who holds the gateway token.

use crate::domain::error::GatewayError;
use crate::domain::memory::{NewFactRequest, PeopleDto, PersonDto, PersonMemoryDto};
use sintra_identity::Directory;
use sintra_memory::{Fact, FactSource, MemoryService, Profile, Remembered, Selector};
use sintra_shared::{DomainError, PrincipalId};
use std::sync::Arc;

/// Longest principal id accepted in a path.
const MAX_ID: usize = 200;

/// `/memory` use cases.
pub struct MemoryAdminService {
    memory: Arc<MemoryService>,
    directory: Directory,
}

impl MemoryAdminService {
    /// Creates the service; `directory` names the people of `acl.toml`.
    pub fn new(memory: Arc<MemoryService>, directory: Directory) -> Self {
        Self { memory, directory }
    }

    /// Listed people first, then everyone else with something stored.
    pub async fn people(&self) -> Result<PeopleDto, GatewayError> {
        let stored = self.memory.people().await.map_err(GatewayError::Memory)?;
        let mut people: Vec<PersonDto> = self
            .directory
            .people()
            .iter()
            .map(|person| {
                let found = stored.iter().find(|s| s.id == person.id);
                PersonDto {
                    id: person.id.to_string(),
                    name: person.name.clone(),
                    facts: found.map_or(0, |s| s.facts),
                    has_profile: found.is_some_and(|s| s.has_profile),
                    listed: true,
                }
            })
            .collect();
        for summary in stored {
            if self.directory.person(&summary.id).is_none() {
                people.push(PersonDto {
                    id: summary.id.to_string(),
                    name: None,
                    facts: summary.facts,
                    has_profile: summary.has_profile,
                    listed: false,
                });
            }
        }
        Ok(PeopleDto {
            enabled: self.memory.settings().memory().enabled,
            people,
        })
    }

    /// One person's profile and facts.
    pub async fn person(&self, id: &str) -> Result<PersonMemoryDto, GatewayError> {
        let person = principal(id)?;
        let profile = self
            .memory
            .profile(&person)
            .await
            .map_err(GatewayError::Memory)?;
        let facts = self
            .memory
            .list(&person)
            .await
            .map_err(GatewayError::Memory)?;
        Ok(PersonMemoryDto {
            acl_timezone: self.directory.person(&person).and_then(|p| p.timezone),
            id: person.to_string(),
            profile,
            facts,
        })
    }

    /// Replaces a person's profile.
    pub async fn save_profile(&self, id: &str, profile: &Profile) -> Result<Profile, GatewayError> {
        let person = principal(id)?;
        self.memory
            .replace_profile(&person, profile)
            .await
            .map_err(GatewayError::Memory)?;
        self.memory
            .profile(&person)
            .await
            .map_err(GatewayError::Memory)
    }

    /// Adds a fact as the owner entered it.
    pub async fn add_fact(&self, id: &str, request: &NewFactRequest) -> Result<(), GatewayError> {
        let person = principal(id)?;
        let result = self
            .memory
            .remember(
                &person,
                &request.text,
                request.key.as_deref(),
                FactSource::Explicit,
            )
            .await
            .map_err(GatewayError::Memory)?;
        tracing::debug!(
            added = matches!(result, Remembered::Added(_)),
            "fact saved from the dashboard"
        );
        Ok(())
    }

    /// Pins or unpins a fact.
    pub async fn pin(&self, id: &str, fact: i64, pinned: bool) -> Result<Fact, GatewayError> {
        let person = principal(id)?;
        self.memory
            .pin(&person, fact, pinned)
            .await
            .map_err(GatewayError::Memory)
    }

    /// Forgets a fact.
    pub async fn forget(&self, id: &str, fact: i64) -> Result<(), GatewayError> {
        let person = principal(id)?;
        self.memory
            .forget(&person, &Selector::Id(fact))
            .await
            .map(drop)
            .map_err(GatewayError::Memory)
    }
}

fn principal(id: &str) -> Result<PrincipalId, GatewayError> {
    let id = id.trim();
    if id.is_empty() || id.chars().count() > MAX_ID {
        return Err(GatewayError::Memory(DomainError::invalid(
            "invalid person id",
        )));
    }
    Ok(PrincipalId::new(id))
}
