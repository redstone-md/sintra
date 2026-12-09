//! Languages Sintra speaks. Russian and English are equal first-class locales.

use serde::{Deserialize, Serialize};

/// A supported language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    /// Russian.
    Ru,
    /// English.
    En,
}

impl Locale {
    /// Guesses the locale of a short utterance from its script: any Cyrillic letter means Russian.
    pub fn detect(text: &str) -> Self {
        if text
            .chars()
            .any(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё'))
        {
            Self::Ru
        } else {
            Self::En
        }
    }
}
