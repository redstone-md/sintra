//! The text front-end: what a voice is given in place of the reply's text.

pub mod cleanup;
pub mod ru;

/// How a voice family takes word stress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StressMarks {
    /// No stress channel: espeak-ng reads «+» as «плюс» and ignores U+0301,
    /// and Supertonic's output does not change with either. Such voices get
    /// ё restored and no marks.
    #[default]
    None,
    /// `+` before the stressed vowel, as Vosk's phonemizer reads it.
    Plus,
}

/// Restores ё and places word stress in Russian text.
pub trait Accentuator: Send + Sync {
    /// `text` with ё restored and, when `stress` is set, `+` before the
    /// stressed vowel of every word of more than one syllable.
    fn accentuate(&self, text: &str, stress: bool) -> String;
}
