//! Interprets phrases sent by the dashboard.

use crate::domain::error::GatewayError;
use sintra_voice::{Interpretation, PhraseInterpreter};

/// Runs a bounded phrase through the voice interpreter.
pub struct ParseService {
    interpreter: PhraseInterpreter,
    max_chars: usize,
}

impl ParseService {
    /// Longest phrase accepted by default, in characters.
    pub const DEFAULT_MAX_CHARS: usize = 500;

    /// Creates the service.
    pub fn new(interpreter: PhraseInterpreter, max_chars: usize) -> Self {
        Self {
            interpreter,
            max_chars,
        }
    }

    /// Interprets the phrase, or rejects it when it is too long.
    pub fn parse(&self, phrase: &str) -> Result<Interpretation, GatewayError> {
        if phrase.chars().count() > self.max_chars {
            return Err(GatewayError::PhraseTooLong {
                max_chars: self.max_chars,
            });
        }
        Ok(self.interpreter.interpret(phrase))
    }
}

impl Default for ParseService {
    fn default() -> Self {
        Self::new(PhraseInterpreter::default(), Self::DEFAULT_MAX_CHARS)
    }
}
