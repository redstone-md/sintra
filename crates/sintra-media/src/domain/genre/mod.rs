//! Maps Russian and English genre and mood words to the English tags radio-browser
//! understands, and tells genre requests from specific ones.

mod lexicon;

pub use lexicon::Modifier;

use crate::domain::request::RequestKind;
use lexicon::{Role, prepare, role};

/// Radio tags for a modifier with one genre that stations do carry.
const RADIO_COMBOS: &[(Modifier, &str, &str)] = &[(Modifier::Classics, "rock", "classic rock")];

/// Characters that mark a typed request as a specific title: quotes and an
/// "artist - title" dash.
const TITLE_MARKS: &[&str] = &["\"", "«", "»", "“", "”", " - ", " — ", " – "];

/// Translates genre words and tells genre requests apart from specific ones.
#[derive(Debug, Clone, Copy, Default)]
pub struct GenreDictionary;

impl GenreDictionary {
    /// Translates every known genre word to its English tag and keeps other words.
    /// Filler words are dropped.
    pub fn normalize(&self, text: &str) -> String {
        let text = prepare(text);
        let mut tags: Vec<&str> = Vec::new();
        for word in text.split_whitespace() {
            let tag = match role(word) {
                Role::Filler => continue,
                Role::Tag(tag) => tag,
                Role::Classic => "classical",
                Role::Modifier(modifier) => modifier.phrase(),
                Role::Other => word,
            };
            if tags.last() != Some(&tag) {
                tags.push(tag);
            }
        }
        tags.join(" ")
    }

    /// True when every meaningful word is a genre, mood or modifier, as in
    /// "русский рок", "some jazz" or "реп классика".
    pub fn is_genre(&self, text: &str) -> bool {
        let text = prepare(text);
        let mut words = text
            .split_whitespace()
            .map(role)
            .filter(|r| *r != Role::Filler)
            .peekable();
        words.peek().is_some() && words.all(|r| r != Role::Other)
    }

    /// What kind of request `text` is; see [`RequestKind`].
    pub fn classify(&self, text: &str) -> RequestKind {
        let trimmed = text.trim();
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            return RequestKind::Link;
        }
        if TITLE_MARKS.iter().any(|mark| trimmed.contains(mark)) {
            return RequestKind::Specific;
        }
        let prepared = prepare(trimmed);
        let roles: Vec<Role> = prepared
            .split_whitespace()
            .map(role)
            .filter(|r| *r != Role::Filler)
            .collect();
        if roles.is_empty() {
            return RequestKind::Generic;
        }
        if roles.contains(&Role::Other) {
            return RequestKind::Specific;
        }
        let mut tags: Vec<&str> = Vec::new();
        for role in &roles {
            if let Role::Tag(tag) = role
                && !tags.contains(tag)
            {
                tags.push(tag);
            }
        }
        let mut modifier = roles.iter().find_map(|r| match r {
            Role::Modifier(m) => Some(*m),
            _ => None,
        });
        if roles.contains(&Role::Classic) {
            if tags.is_empty() && modifier.is_none() {
                tags.push("classical");
            } else {
                modifier.get_or_insert(Modifier::Classics);
            }
        }
        station_or_mix(&tags, modifier)
    }
}

/// Radio for plain genres and the combinations stations are tagged with, a
/// catalogue mix for the rest.
fn station_or_mix(tags: &[&str], modifier: Option<Modifier>) -> RequestKind {
    let genre = tags.join(" ");
    let Some(modifier) = modifier else {
        return RequestKind::Station { tag: genre };
    };
    if genre.is_empty() {
        // "90s", "хиты": stations carry decade and hit tags.
        let tag = match modifier {
            Modifier::Hits => "hits",
            other => other.phrase(),
        };
        return RequestKind::Station { tag: tag.into() };
    }
    if let Some((_, _, tag)) = RADIO_COMBOS
        .iter()
        .find(|(m, g, _)| *m == modifier && *g == genre)
    {
        return RequestKind::Station { tag: (*tag).into() };
    }
    RequestKind::Mix {
        search: format!("{} {genre} mix", modifier.phrase()),
        genre,
    }
}

#[cfg(test)]
mod tests {
    use super::GenreDictionary;
    use crate::domain::request::RequestKind;

    fn station(tag: &str) -> RequestKind {
        RequestKind::Station { tag: tag.into() }
    }

    #[test]
    fn russian_genres_become_english_tags() {
        let d = GenreDictionary;
        assert_eq!(d.normalize("джаз"), "jazz");
        assert_eq!(d.normalize("русский рок"), "russian rock");
        assert_eq!(d.normalize("немного спокойной музыки"), "relax");
    }

    #[test]
    fn a_named_artist_is_not_a_genre() {
        let d = GenreDictionary;
        assert!(d.is_genre("джазовую музыку"));
        assert!(d.is_genre("some lofi"));
        assert!(!d.is_genre("кино группа крови"));
        assert!(!d.is_genre("музыку"));
    }

    #[test]
    fn words_sharing_a_genre_prefix_are_not_genres() {
        let d = GenreDictionary;
        for word in [
            "металлику",
            "технологию",
            "рокки",
            "индийскую",
            "трансляцию",
            "попурри",
        ] {
            assert!(!d.is_genre(word), "{word}");
        }
        assert!(d.is_genre("классическую музыку"));
        assert!(d.is_genre("джазик"));
        assert_eq!(d.normalize("хип хоп"), "hip hop");
    }

    #[test]
    fn requests_are_classified_by_their_words() {
        let d = GenreDictionary;
        assert_eq!(d.classify("джаз"), station("jazz"));
        assert_eq!(d.classify("рэп"), station("hip hop"));
        assert_eq!(d.classify("реп"), station("hip hop"));
        assert_eq!(d.classify("lofi"), station("lofi"));
        assert_eq!(d.classify("классику"), station("classical"));
        assert_eq!(d.classify("классический рок"), station("classic rock"));
        assert_eq!(
            d.classify("реп классика"),
            RequestKind::Mix {
                genre: "hip hop".into(),
                search: "classic hip hop mix".into()
            }
        );
        assert_eq!(
            d.classify("old school hip hop"),
            RequestKind::Mix {
                genre: "hip hop".into(),
                search: "classic hip hop mix".into()
            }
        );
        assert_eq!(
            d.classify("рэп 90-х"),
            RequestKind::Mix {
                genre: "hip hop".into(),
                search: "90s hip hop mix".into()
            }
        );
        assert_eq!(d.classify("9 грамм тень"), RequestKind::Specific);
        assert_eq!(d.classify("Rock - Song"), RequestKind::Specific);
        assert_eq!(d.classify("музыку"), RequestKind::Generic);
        assert_eq!(d.classify("something"), RequestKind::Generic);
        assert_eq!(d.classify("https://x.y/z"), RequestKind::Link);
    }
}
