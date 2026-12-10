//! What Sintra says about the conversation itself.

use sintra_shared::Locale;

/// A short spoken line about the conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversationNotice {
    /// Only the name was heard: Sintra listens for the next phrase.
    Listening,
    /// Chat mode is on.
    ChatOn,
    /// Chat mode was turned off.
    ChatOff,
    /// Chat mode ended after a long silence.
    ChatIdle,
}

impl ConversationNotice {
    /// The line in `locale`.
    pub fn text(self, locale: Locale) -> &'static str {
        let ru = locale == Locale::Ru;
        match (self, ru) {
            (Self::Listening, true) => "Да?",
            (Self::Listening, false) => "Yes?",
            (Self::ChatOn, true) => "Давай! Теперь можно без имени.",
            (Self::ChatOn, false) => "Sure, let's chat. No need to say my name.",
            (Self::ChatOff, true) => "Хорошо, больше не болтаю.",
            (Self::ChatOff, false) => "Okay, I'll stop chatting.",
            (Self::ChatIdle, true) => "Что-то тихо. Выхожу из режима болтовни.",
            (Self::ChatIdle, false) => "It's quiet, so I'm leaving chat mode.",
        }
    }
}
