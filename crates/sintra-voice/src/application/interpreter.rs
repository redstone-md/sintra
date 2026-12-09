//! One phrase through addressing and the fast path, as `sintra parse` and the
//! gateway report it.

use crate::application::fast_path::FastPath;
use crate::domain::addressing::Addressing;
use crate::domain::intent::FastIntent;
use serde::Serialize;

/// How Sintra understood a phrase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Interpretation {
    /// Whether the phrase called Sintra by name.
    pub addressed: bool,
    /// Normalized text without the call and the name.
    pub text: String,
    /// The fast command, or `None` when the agent would handle the text.
    pub fast_intent: Option<FastIntent>,
}

/// Runs [`Addressing`] and then the [`FastPath`] on a phrase.
pub struct PhraseInterpreter {
    addressing: Addressing,
    fast_path: FastPath,
}

impl Default for PhraseInterpreter {
    fn default() -> Self {
        Self::new(Addressing::default(), FastPath::default())
    }
}

impl PhraseInterpreter {
    /// Creates an interpreter over the given matcher and grammars.
    pub fn new(addressing: Addressing, fast_path: FastPath) -> Self {
        Self {
            addressing,
            fast_path,
        }
    }

    /// Interprets one phrase.
    pub fn interpret(&self, phrase: &str) -> Interpretation {
        let addressed = self.addressing.resolve(phrase);
        let fast_intent = self.fast_path.parse(&addressed.text);
        Interpretation {
            addressed: addressed.by_name,
            text: addressed.text,
            fast_intent,
        }
    }
}
