//! A [`RecentLog`] in process memory, for tests and runs without
//! `sintra.db`. Messages are lost on exit.

use crate::domain::recent::{Here, RecentLog, RecentMessage};
use async_trait::async_trait;
use sintra_shared::{DomainError, PrincipalId};
use std::sync::{Mutex, PoisonError};

/// Logged messages in a list, oldest first.
#[derive(Default)]
pub struct InMemoryRecent {
    messages: Mutex<Vec<(PrincipalId, RecentMessage)>>,
}

impl InMemoryRecent {
    /// An empty log.
    pub fn new() -> Self {
        Self::default()
    }

    fn with<T>(&self, work: impl FnOnce(&mut Vec<(PrincipalId, RecentMessage)>) -> T) -> T {
        work(&mut self.messages.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

#[async_trait]
impl RecentLog for InMemoryRecent {
    async fn append(
        &self,
        person: &PrincipalId,
        messages: &[RecentMessage],
        expire_before: i64,
    ) -> Result<(), DomainError> {
        self.with(|log| {
            log.retain(|(_, message)| message.at >= expire_before);
            log.extend(messages.iter().map(|m| (person.clone(), m.clone())));
        });
        Ok(())
    }

    async fn recent(
        &self,
        person: &PrincipalId,
        here: &Here,
        since: i64,
        limit: usize,
    ) -> Result<Vec<RecentMessage>, DomainError> {
        Ok(self.with(|log| {
            log.iter()
                .rev()
                .filter(|(who, m)| who == person && m.at >= since && !here.contains(&m.place))
                .take(limit)
                .map(|(_, m)| m.clone())
                .collect()
        }))
    }

    async fn forget_place(&self, place: &str) -> Result<(), DomainError> {
        self.with(|log| log.retain(|(_, message)| message.place != place));
        Ok(())
    }
}
