//! `[agent] context_budget`: the history budget, sized from the model or fixed.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How many tokens of history a turn may carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContextBudget {
    /// Sized from the answering model's context window (`"auto"`).
    #[default]
    Auto,
    /// A fixed number of tokens.
    Tokens(usize),
}

impl ContextBudget {
    /// The fixed number of tokens, or `None` for `"auto"`.
    pub fn tokens(self) -> Option<usize> {
        match self {
            Self::Auto => None,
            Self::Tokens(tokens) => Some(tokens),
        }
    }
}

impl Serialize for ContextBudget {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Auto => serializer.serialize_str("auto"),
            Self::Tokens(tokens) => serializer.serialize_u64(*tokens as u64),
        }
    }
}

impl<'de> Deserialize<'de> for ContextBudget {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Tokens(usize),
            Word(String),
        }
        match Raw::deserialize(deserializer)? {
            Raw::Tokens(tokens) => Ok(Self::Tokens(tokens)),
            Raw::Word(word) if word == "auto" => Ok(Self::Auto),
            Raw::Word(word) => Err(serde::de::Error::custom(format!(
                "context_budget must be \"auto\" or a number of tokens, not {word:?}"
            ))),
        }
    }
}
