//! Phrase grammars for fast commands. Each language is a [`Lexicon`]; one
//! [`LexiconGrammar`] engine interprets any lexicon, so adding a language is data only.

mod en;
mod ru;

use crate::domain::intent::{FastIntent, VolumeChange};
use crate::domain::numbers::first_number;
use sintra_media::{MusicQuery, SourceKind};

/// Parses normalized, addressed text into a fast intent.
pub trait Grammar: Send + Sync {
    /// Returns the intent, or `None` when the text is not a fast command.
    fn parse(&self, text: &str) -> Option<FastIntent>;
}

/// Words and phrases of one language.
#[derive(Debug)]
pub struct Lexicon {
    /// Tokens dropped at the start and end: "пожалуйста", "please".
    pub polite: &'static [&'static str],
    /// Phrases that start a play request: "включи", "put on".
    pub play: &'static [&'static str],
    /// Phrases naming a source, removed from the query: "на радио", "from spotify".
    pub sources: &'static [(&'static str, SourceKind)],
    /// Whole-utterance phrases per command.
    pub pause: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub resume: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub stop: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub skip: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub now_playing: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub mute: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub unmute: &'static [&'static str],
    /// Tokens that raise the volume: "громче", "louder", "up".
    pub louder: &'static [&'static str],
    /// Tokens that lower the volume.
    pub quieter: &'static [&'static str],
    /// Modifiers for a small step: "чуть", "bit".
    pub small: &'static [&'static str],
    /// Modifiers for a big step: "намного", "much".
    pub big: &'static [&'static str],
    /// Tokens that introduce an absolute level: "громкость", "volume".
    pub level: &'static [&'static str],
}

/// Interprets a [`Lexicon`].
#[derive(Debug)]
pub struct LexiconGrammar {
    lexicon: &'static Lexicon,
}

impl LexiconGrammar {
    /// Russian commands.
    pub fn russian() -> Self {
        Self {
            lexicon: &ru::LEXICON,
        }
    }

    /// English commands.
    pub fn english() -> Self {
        Self {
            lexicon: &en::LEXICON,
        }
    }

    fn volume(&self, tokens: &[&str]) -> Option<VolumeChange> {
        let lx = self.lexicon;
        let has = |set: &[&str]| tokens.iter().any(|t| set.contains(t));
        if has(lx.level)
            && let Some(n) = first_number(tokens)
        {
            return Some(VolumeChange::from_spoken_level(n));
        }
        let direction = match (has(lx.louder), has(lx.quieter)) {
            (true, false) => 1,
            (false, true) => -1,
            _ => return None,
        };
        let size = if has(lx.small) {
            VolumeChange::SMALL_STEP
        } else if has(lx.big) {
            VolumeChange::BIG_STEP
        } else {
            VolumeChange::STEP
        };
        Some(VolumeChange::Step(direction * size))
    }

    fn play(&self, text: &str) -> Option<FastIntent> {
        let rest = self.lexicon.play.iter().find_map(|verb| {
            text.strip_prefix(verb)
                .filter(|r| r.is_empty() || r.starts_with(' '))
        })?;
        let mut padded = format!(" {} ", rest.trim());
        let mut source = None;
        for (phrase, kind) in self.lexicon.sources {
            let needle = format!(" {phrase} ");
            if let Some(at) = padded.find(&needle) {
                padded.replace_range(at..at + needle.len(), " ");
                source = Some(*kind);
                break;
            }
        }
        let query = padded.trim().to_string();
        if query.is_empty() && source.is_none() {
            return Some(FastIntent::Resume);
        }
        Some(FastIntent::Play(MusicQuery {
            text: query,
            source,
        }))
    }
}

impl Grammar for LexiconGrammar {
    fn parse(&self, text: &str) -> Option<FastIntent> {
        let lx = self.lexicon;
        let mut tokens: Vec<&str> = text.split(' ').filter(|t| !t.is_empty()).collect();
        // Politeness only at the edges: "please" inside a song title stays.
        while tokens.first().is_some_and(|t| lx.polite.contains(t)) {
            tokens.remove(0);
        }
        while tokens.last().is_some_and(|t| lx.polite.contains(t)) {
            tokens.pop();
        }
        let text = tokens.join(" ");
        let phrases: [(&[&str], FastIntent); 7] = [
            (lx.mute, FastIntent::Volume(VolumeChange::Mute)),
            (lx.unmute, FastIntent::Volume(VolumeChange::Unmute)),
            (lx.pause, FastIntent::Pause),
            (lx.resume, FastIntent::Resume),
            (lx.stop, FastIntent::Stop),
            (lx.skip, FastIntent::Skip),
            (lx.now_playing, FastIntent::NowPlaying),
        ];
        if let Some((_, intent)) = phrases
            .into_iter()
            .find(|(set, _)| set.contains(&text.as_str()))
        {
            return Some(intent);
        }
        if let Some(change) = self.volume(&tokens) {
            return Some(FastIntent::Volume(change));
        }
        self.play(&text)
    }
}
