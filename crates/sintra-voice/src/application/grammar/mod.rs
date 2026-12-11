//! Phrase grammars for fast commands. Each language is a [`Lexicon`]; one
//! [`LexiconGrammar`] engine interprets any lexicon, so adding a language is data only.

mod en;
mod lexicon;
mod ru;

pub use lexicon::Lexicon;

use crate::domain::intent::{FastIntent, VolumeChange};
use crate::domain::numbers::{first_number, is_number};
use sintra_media::{GenreDictionary, MusicQuery, SourceKind};

/// Parses normalized, addressed text into a fast intent.
pub trait Grammar: Send + Sync {
    /// Returns the intent, or `None` when the text is not a fast command.
    fn parse(&self, text: &str) -> Option<FastIntent>;
}

/// Interprets a [`Lexicon`].
#[derive(Debug)]
pub struct LexiconGrammar {
    lexicon: &'static Lexicon,
}

/// The text after `phrase` when the text starts with it as whole words.
fn after_prefix<'a>(text: &'a str, phrase: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(phrase)?;
    (rest.is_empty() || rest.starts_with(' ')).then(|| rest.trim_start())
}

/// The text before `phrase` when the text ends with it as whole words.
fn before_suffix<'a>(text: &'a str, phrase: &str) -> Option<&'a str> {
    let rest = text.strip_suffix(phrase)?;
    (rest.is_empty() || rest.ends_with(' ')).then(|| rest.trim_end())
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

    /// Drops politeness at the edges: "please" inside a song title stays.
    fn strip_polite(&self, text: &str) -> String {
        let lx = self.lexicon;
        let mut text = text.trim();
        let lead = || lx.polite.iter().chain(lx.polite_lead);
        while let Some(rest) = lead().find_map(|p| after_prefix(text, p)) {
            text = rest;
        }
        while let Some(rest) = lx.polite.iter().find_map(|p| before_suffix(text, p)) {
            text = rest;
        }
        text.to_string()
    }

    /// A volume command made of volume words only. A direction with a number is a
    /// relative change ("громче на 20"); a level word with a number and no direction
    /// is absolute, in percent.
    fn volume(&self, text: &str) -> Option<VolumeChange> {
        let lx = self.lexicon;
        let tokens: Vec<&str> = text.split_whitespace().collect();
        let volume_word = |t: &&str| lx.is_volume_word(t) || is_number(t);
        if tokens.is_empty() || !tokens.iter().all(volume_word) {
            return None;
        }
        let has = |set: &[&str]| tokens.iter().any(|t| set.contains(t));
        let anchored = has(lx.anchors);
        let up = has(lx.louder) || anchored && has(lx.up);
        let down = has(lx.quieter) || anchored && has(lx.down);
        let number = first_number(&tokens);
        let direction = match (up, down) {
            (true, false) => 1,
            (false, true) => -1,
            (false, false) => {
                return match number {
                    Some(n) if has(lx.level) => Some(VolumeChange::from_percent(n)),
                    _ => None,
                };
            }
            (true, true) => return None,
        };
        if let Some(n) = number {
            return Some(VolumeChange::by(direction, n));
        }
        let size = if has(lx.small) {
            VolumeChange::SMALL_STEP
        } else if has(lx.big) {
            VolumeChange::BIG_STEP
        } else {
            VolumeChange::STEP
        };
        Some(VolumeChange::Step(direction * size))
    }

    /// Whether the query reads as a sentence rather than a name: it holds a
    /// clause word of [`Lexicon::clause_words`].
    fn is_clause(&self, query: &str) -> bool {
        query
            .split_whitespace()
            .any(|t| self.lexicon.clause_words.contains(&t))
    }

    /// Reads what follows a play verb. `None` for devices such as "свет".
    fn play(&self, rest: &str) -> Option<FastIntent> {
        let lx = self.lexicon;
        if rest.is_empty() {
            return Some(FastIntent::Resume);
        }
        let leads = |set: &[&str]| set.iter().any(|w| after_prefix(rest, w).is_some());
        if leads(lx.non_media) || leads(lx.recipients) || self.is_clause(rest) {
            return None;
        }
        let query = |text: &str, source| {
            Some(FastIntent::Play(MusicQuery {
                text: text.into(),
                source,
            }))
        };
        if let Some((text, kind)) = lx
            .sources
            .iter()
            .find_map(|(phrase, kind)| before_suffix(rest, phrase).map(|t| (t, *kind)))
        {
            return query(text, Some(kind));
        }
        let radio = lx.radio.iter().find_map(|r| after_prefix(rest, r));
        if let Some(genre) = radio.filter(|g| g.is_empty() || GenreDictionary.is_genre(g)) {
            return query(genre, Some(SourceKind::Radio));
        }
        query(rest, None)
    }
}

impl Grammar for LexiconGrammar {
    fn parse(&self, text: &str) -> Option<FastIntent> {
        let lx = self.lexicon;
        let text = self.strip_polite(text);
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
        if let Some(name) = lx
            .sound
            .iter()
            .find_map(|phrase| after_prefix(&text, phrase))
            .filter(|name| !name.is_empty() && self.volume(&text).is_none())
        {
            return Some(FastIntent::Sound(name.to_owned()));
        }
        // A play verb wins unless only volume words follow it ("включи погромче"),
        // so titles such as "louder than words" are not read as volume.
        if let Some(rest) = lx.play.iter().find_map(|verb| after_prefix(&text, verb)) {
            // "включи, пожалуйста, джаз", "play some jazz": politeness and
            // quantity words right after the verb.
            let rest = lx
                .polite
                .iter()
                .find_map(|p| after_prefix(rest, p))
                .unwrap_or(rest);
            let rest = lx
                .play_filler
                .iter()
                .find_map(|f| after_prefix(rest, f).filter(|r| !r.is_empty()))
                .unwrap_or(rest);
            return match self.volume(rest) {
                Some(change) => Some(FastIntent::Volume(change)),
                None => self.play(rest),
            };
        }
        self.volume(&text).map(FastIntent::Volume)
    }
}
