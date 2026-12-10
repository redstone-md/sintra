//! The short interface tones Sintra synthesizes itself. Recorded sounds,
//! from a laugh to a drum roll, come from the soundpad instead.

use crate::domain::normalize::normalize;

/// A synthesized tone. Each has Russian and English names; the first of
/// each is the one the agent is taught.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tone {
    /// A bell.
    Ding,
    /// A rising three-note chime.
    Success,
    /// A low falling buzz.
    Error,
    /// Air rushing past.
    Whoosh,
    /// A clock's tick-tock.
    Tick,
    /// A bubble pop.
    Pop,
}

impl Tone {
    /// Every tone, in the order the agent is taught them.
    pub const ALL: [Self; 6] = [
        Self::Ding,
        Self::Success,
        Self::Error,
        Self::Whoosh,
        Self::Tick,
        Self::Pop,
    ];

    /// Russian names, the taught one first.
    pub fn ru(self) -> &'static [&'static str] {
        match self {
            Self::Ding => &["дзынь", "звонок"],
            Self::Success => &["успех", "готово"],
            Self::Error => &["ошибка"],
            Self::Whoosh => &["вжух", "свист"],
            Self::Tick => &["тик", "тиканье"],
            Self::Pop => &["чпок", "хлопок"],
        }
    }

    /// English names, the taught one first.
    pub fn en(self) -> &'static [&'static str] {
        match self {
            Self::Ding => &["ding", "bell"],
            Self::Success => &["success", "done"],
            Self::Error => &["error"],
            Self::Whoosh => &["whoosh", "swoosh"],
            Self::Tick => &["tick", "ticking"],
            Self::Pop => &["pop"],
        }
    }

    /// The English name.
    pub fn key(self) -> &'static str {
        self.en()[0]
    }

    /// The tone a name means, in either language.
    pub fn named(name: &str) -> Option<Self> {
        let name = normalize(name);
        Self::ALL.into_iter().find(|tone| {
            tone.ru()
                .iter()
                .chain(tone.en())
                .any(|alias| normalize(alias) == name)
        })
    }
}
