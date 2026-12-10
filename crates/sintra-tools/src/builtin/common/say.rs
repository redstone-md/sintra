//! Picking the Russian or English wording of a reply.

use sintra_shared::Locale;

/// A phrase in both languages Sintra speaks.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Phrase {
    /// English wording.
    pub en: &'static str,
    /// Russian wording.
    pub ru: &'static str,
}

impl Phrase {
    /// The wording for `locale`.
    pub(crate) fn get(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => self.en,
            Locale::Ru => self.ru,
        }
    }
}

/// Shorthand for building a [`Phrase`].
pub(crate) const fn phrase(en: &'static str, ru: &'static str) -> Phrase {
    Phrase { en, ru }
}
