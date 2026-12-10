//! Sound effects the agent can play between words.

use crate::domain::normalize::normalize;

/// A short sound effect. Each has Russian and English names; the first of
/// each is the one the agent is taught, the English one also names a
/// user's replacement file (`laugh.wav`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sound {
    /// A short breathy laugh.
    Laugh,
    /// A breath out.
    Sigh,
    /// A bell.
    Ding,
    /// A rising three-note chime.
    Success,
    /// A low falling buzz.
    Error,
    /// A brass flourish.
    Fanfare,
    /// A snare roll ending on a hit.
    Drumroll,
    /// Air rushing past.
    Whoosh,
    /// A clock's tick-tock.
    Tick,
    /// A bubble pop.
    Pop,
}

impl Sound {
    /// Every sound, in the order the agent is taught them.
    pub const ALL: [Self; 10] = [
        Self::Laugh,
        Self::Sigh,
        Self::Ding,
        Self::Success,
        Self::Error,
        Self::Fanfare,
        Self::Drumroll,
        Self::Whoosh,
        Self::Tick,
        Self::Pop,
    ];

    /// Russian names, the taught one first.
    pub fn ru(self) -> &'static [&'static str] {
        match self {
            Self::Laugh => &["смех", "смешок", "хаха"],
            Self::Sigh => &["вздох"],
            Self::Ding => &["дзынь", "звонок"],
            Self::Success => &["успех", "готово"],
            Self::Error => &["ошибка", "провал"],
            Self::Fanfare => &["фанфары"],
            Self::Drumroll => &["барабан", "барабанная дробь"],
            Self::Whoosh => &["вжух", "свист"],
            Self::Tick => &["тик", "тиканье"],
            Self::Pop => &["чпок", "хлопок"],
        }
    }

    /// English names, the taught one first.
    pub fn en(self) -> &'static [&'static str] {
        match self {
            Self::Laugh => &["laugh", "chuckle", "haha"],
            Self::Sigh => &["sigh"],
            Self::Ding => &["ding", "bell"],
            Self::Success => &["success", "done"],
            Self::Error => &["error", "fail"],
            Self::Fanfare => &["fanfare"],
            Self::Drumroll => &["drumroll", "drum roll", "drum"],
            Self::Whoosh => &["whoosh", "swoosh"],
            Self::Tick => &["tick", "ticking"],
            Self::Pop => &["pop"],
        }
    }

    /// The English name, used for replacement files.
    pub fn key(self) -> &'static str {
        self.en()[0]
    }

    /// The sound a name means, in either language.
    pub fn named(name: &str) -> Option<Self> {
        let name = normalize(name);
        Self::ALL.into_iter().find(|sound| {
            sound
                .ru()
                .iter()
                .chain(sound.en())
                .any(|alias| normalize(alias) == name)
        })
    }
}
