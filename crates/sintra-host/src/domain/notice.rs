//! Short replies the host sends instead of an agent answer.

use sintra_shared::Locale;

/// A reply the host writes itself, in the principal's language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// The message has no text.
    Empty,
    /// The message is longer than the agent accepts.
    TooLong {
        /// Limit in characters.
        max_chars: usize,
    },
    /// Every LLM provider failed.
    LlmUnavailable,
    /// Too many messages wait in the conversation; later ones were dropped.
    Busy,
}

impl Notice {
    /// The text in `locale`.
    pub fn text(self, locale: Locale) -> String {
        match (self, locale) {
            (Self::Empty, Locale::Ru) => "Сообщение пустое: напишите, что нужно.".to_owned(),
            (Self::Empty, Locale::En) => "The message is empty: write what you need.".to_owned(),
            (Self::TooLong { max_chars }, Locale::Ru) => {
                format!("Слишком длинное сообщение: не больше {max_chars} символов.")
            }
            (Self::TooLong { max_chars }, Locale::En) => {
                format!("The message is too long: at most {max_chars} characters.")
            }
            (Self::LlmUnavailable, Locale::Ru) => {
                "Языковая модель сейчас недоступна. Попробуйте позже.".to_owned()
            }
            (Self::LlmUnavailable, Locale::En) => {
                "The language model is unavailable right now. Try again later.".to_owned()
            }
            (Self::Busy, Locale::Ru) => {
                "Я ещё отвечаю на прошлые сообщения, новые пропускаю. Напишите чуть позже."
                    .to_owned()
            }
            (Self::Busy, Locale::En) => {
                "I'm still answering earlier messages and skip new ones. Write again in a moment."
                    .to_owned()
            }
        }
    }
}
