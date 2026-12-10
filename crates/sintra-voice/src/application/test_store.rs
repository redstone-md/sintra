//! An in-memory [`StateStore`] for tests.

use async_trait::async_trait;
use sintra_shared::{DomainError, SavedState, StateStore};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

/// Keeps values in a map; the scope and age are ignored.
#[derive(Default)]
pub struct Store(pub Mutex<BTreeMap<String, String>>);

#[async_trait]
impl StateStore for Store {
    async fn load(&self, _: &str, _: Option<Duration>) -> Result<Vec<SavedState>, DomainError> {
        let rows = self.0.lock().unwrap();
        Ok(rows
            .iter()
            .map(|(key, value)| SavedState {
                key: key.clone(),
                value: value.clone(),
                age: Duration::ZERO,
            })
            .collect())
    }

    async fn save(&self, _: &str, key: &str, value: String) -> Result<(), DomainError> {
        self.0.lock().unwrap().insert(key.to_owned(), value);
        Ok(())
    }

    async fn remove(&self, _: &str, key: &str) -> Result<(), DomainError> {
        self.0.lock().unwrap().remove(key);
        Ok(())
    }
}
