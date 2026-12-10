//! Notes and lists kept per person in the runtime state of `sintra.db`.
//! Every scope carries the principal id, so a person only ever reaches
//! their own records.

use super::matching::{find, list_key};
use serde::{Deserialize, Serialize};
use sintra_shared::{DomainError, PrincipalId, StateStore};
use std::sync::Arc;

/// Most notes one person keeps.
pub(crate) const MAX_NOTES: usize = 200;
/// Most lists one person keeps.
pub(crate) const MAX_LISTS: usize = 30;
/// Most items on one list.
pub(crate) const MAX_ITEMS: usize = 100;

/// A saved note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Note {
    /// Storage key; time-ordered.
    pub key: String,
    /// The text.
    pub text: String,
}

/// A named list, such as the shopping list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct List {
    /// The name as first given.
    pub name: String,
    /// Items in the order they were added.
    pub items: Vec<String>,
}

/// Personal notes and lists over a [`StateStore`].
#[derive(Clone)]
pub(crate) struct PersonalStore {
    state: Arc<dyn StateStore>,
}

impl PersonalStore {
    /// Creates the store.
    pub(crate) fn new(state: Arc<dyn StateStore>) -> Self {
        Self { state }
    }

    /// The person's notes, oldest first.
    pub(crate) async fn notes(&self, person: &PrincipalId) -> Result<Vec<Note>, DomainError> {
        let saved = self.state.load(&scope("notes", person), None).await?;
        Ok(saved
            .into_iter()
            .map(|entry| Note {
                key: entry.key,
                text: entry.value,
            })
            .collect())
    }

    /// Saves a note; refused when the person has [`MAX_NOTES`].
    pub(crate) async fn add_note(
        &self,
        person: &PrincipalId,
        text: &str,
    ) -> Result<(), DomainError> {
        if self.notes(person).await?.len() >= MAX_NOTES {
            return Err(DomainError::invalid("too many notes: delete some first"));
        }
        let key = uuid::Uuid::now_v7().simple().to_string();
        self.state
            .save(&scope("notes", person), &key, text.to_owned())
            .await
    }

    /// Deletes a note by its key.
    pub(crate) async fn remove_note(
        &self,
        person: &PrincipalId,
        key: &str,
    ) -> Result<(), DomainError> {
        self.state.remove(&scope("notes", person), key).await
    }

    /// Every list of the person, in name order.
    pub(crate) async fn lists(
        &self,
        person: &PrincipalId,
    ) -> Result<Vec<(String, List)>, DomainError> {
        let saved = self.state.load(&scope("lists", person), None).await?;
        Ok(saved
            .into_iter()
            .filter_map(|entry| {
                let list = serde_json::from_str(&entry.value).ok()?;
                Some((entry.key, list))
            })
            .collect())
    }

    /// The list `name` refers to, with its storage key; a new empty list
    /// when none matches.
    pub(crate) async fn list(
        &self,
        person: &PrincipalId,
        name: &str,
    ) -> Result<(String, List), DomainError> {
        let lists = self.lists(person).await?;
        let key = list_key(name);
        match find(lists.iter().map(|(key, _)| key.as_str()), &key) {
            Some(index) => Ok(lists[index].clone()),
            None => Ok((
                key,
                List {
                    name: name.trim().to_owned(),
                    items: Vec::new(),
                },
            )),
        }
    }

    /// Saves a list under `key`; an empty list is deleted.
    pub(crate) async fn save_list(
        &self,
        person: &PrincipalId,
        key: &str,
        list: &List,
    ) -> Result<(), DomainError> {
        let scope = scope("lists", person);
        if list.items.is_empty() {
            return self.state.remove(&scope, key).await;
        }
        let known = self.lists(person).await?;
        if known.len() >= MAX_LISTS && !known.iter().any(|(k, _)| k == key) {
            return Err(DomainError::invalid("too many lists: clear one first"));
        }
        let value = serde_json::to_string(list)
            .map_err(|_| DomainError::unavailable("cannot encode the list"))?;
        self.state.save(&scope, key, value).await
    }
}

fn scope(kind: &str, person: &PrincipalId) -> String {
    format!("{kind}/{}", person.as_str())
}
