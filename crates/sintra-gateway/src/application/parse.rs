//! Interprets phrases sent by the dashboard with the configured names.

use crate::domain::error::GatewayError;
use sintra_config::ConfigStore;
use sintra_voice::{Addressing, FastPath, Interpretation, PhraseInterpreter};
use std::sync::{Arc, Mutex, PoisonError};

/// Runs a bounded phrase through the voice interpreter. The interpreter is
/// rebuilt when `voice.names` changes, so a saved configuration applies at once.
pub struct ParseService {
    store: Arc<ConfigStore>,
    max_chars: usize,
    cached: Mutex<Option<(Vec<String>, Arc<PhraseInterpreter>)>>,
}

impl ParseService {
    /// Longest phrase accepted by default, in characters.
    pub const DEFAULT_MAX_CHARS: usize = 500;

    /// Creates the service.
    pub fn new(store: Arc<ConfigStore>, max_chars: usize) -> Self {
        Self {
            store,
            max_chars,
            cached: Mutex::new(None),
        }
    }

    /// Interprets the phrase, or rejects it when it is too long.
    pub fn parse(&self, phrase: &str) -> Result<Interpretation, GatewayError> {
        if phrase.chars().count() > self.max_chars {
            return Err(GatewayError::PhraseTooLong {
                max_chars: self.max_chars,
            });
        }
        Ok(self.interpreter().interpret(phrase))
    }

    fn interpreter(&self) -> Arc<PhraseInterpreter> {
        let names = self.store.get().voice.names.clone();
        let mut cached = self.cached.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((cached_names, interpreter)) = cached.as_ref()
            && *cached_names == names
        {
            return interpreter.clone();
        }
        // Configured names replace the built-in spellings; an empty list keeps them.
        let addressing = if names.is_empty() {
            Addressing::default()
        } else {
            Addressing::new(names.clone())
        };
        let interpreter = Arc::new(PhraseInterpreter::new(addressing, FastPath::default()));
        *cached = Some((names, interpreter.clone()));
        interpreter
    }
}
