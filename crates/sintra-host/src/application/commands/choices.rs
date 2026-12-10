//! The provider each conversation chose with `/model`.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Provider names by conversation key, kept in memory: a restart returns
/// every conversation to the configured order.
#[derive(Default)]
pub(crate) struct ModelChoices {
    chosen: Mutex<HashMap<String, String>>,
}

impl ModelChoices {
    /// The provider `key` prefers, if it chose one.
    pub(crate) fn get(&self, key: &str) -> Option<String> {
        self.lock().get(key).cloned()
    }

    /// Makes `key` prefer `provider`, or forget its choice with `None`.
    pub(crate) fn set(&self, key: &str, provider: Option<String>) {
        let mut chosen = self.lock();
        match provider {
            Some(provider) => chosen.insert(key.to_owned(), provider),
            None => chosen.remove(key),
        };
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, String>> {
        self.chosen.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
