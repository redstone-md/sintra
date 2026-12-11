//! What a voice is given in place of the reply's text.
//!
//! Every voice gets the text without Markdown, emoji and raw links. Russian
//! voices also get numbers, dates, units, money, abbreviations and Latin
//! words as Cyrillic words, and, when RUAccent is installed, ё restored and
//! stress marks in the form the voice family reads (docs/speech.md).

use crate::domain::text::{Accentuator, StressMarks, cleanup, ru};
use sintra_shared::Locale;
use std::sync::Arc;

/// The text front-end shared by every voice.
#[derive(Clone, Default)]
pub struct TextFrontend {
    accentuator: Option<Arc<dyn Accentuator>>,
}

impl TextFrontend {
    /// A front-end that places stress with `accentuator`, if any.
    pub fn new(accentuator: Option<Arc<dyn Accentuator>>) -> Self {
        Self { accentuator }
    }

    /// `text` as a voice of `locale` that takes `marks` should read it.
    pub fn prepare(&self, text: &str, locale: Option<Locale>, marks: StressMarks) -> String {
        let clean = cleanup::clean(text, locale);
        if locale != Some(Locale::Ru) {
            return clean;
        }
        let words = ru::normalize(&clean);
        match &self.accentuator {
            Some(accentuator) => accentuator.accentuate(&words, marks == StressMarks::Plus),
            None => words,
        }
    }
}
