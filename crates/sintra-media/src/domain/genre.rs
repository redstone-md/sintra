//! Maps Russian and English genre and mood words to the English tags radio-browser
//! and Spotify search understand.

/// Russian stems and the English tag each maps to. A stem matches any word that
/// starts with it, so "джаз" covers "джаза", "джазовое" and "джазик".
const RU_STEMS: &[(&str, &str)] = &[
    ("джаз", "jazz"),
    ("блюз", "blues"),
    ("рок", "rock"),
    ("поп", "pop"),
    ("класси", "classical"),
    ("электрон", "electronic"),
    ("хипхоп", "hip hop"),
    ("хип-хоп", "hip hop"),
    ("рэп", "rap"),
    ("метал", "metal"),
    ("панк", "punk"),
    ("инди", "indie"),
    ("лофи", "lofi"),
    ("эмбиент", "ambient"),
    ("техно", "techno"),
    ("хаус", "house"),
    ("транс", "trance"),
    ("фонк", "phonk"),
    ("фанк", "funk"),
    ("соул", "soul"),
    ("диско", "disco"),
    ("регги", "reggae"),
    ("кантри", "country"),
    ("шансон", "chanson"),
    ("чилл", "chillout"),
    ("релакс", "relax"),
    ("спокойн", "relax"),
    ("русск", "russian"),
];

/// English genre and mood words that are already tags.
const EN_TAGS: &[&str] = &[
    "jazz",
    "blues",
    "rock",
    "pop",
    "classical",
    "electronic",
    "hip",
    "hop",
    "rap",
    "metal",
    "punk",
    "indie",
    "lofi",
    "lo-fi",
    "ambient",
    "techno",
    "house",
    "trance",
    "phonk",
    "funk",
    "soul",
    "disco",
    "reggae",
    "country",
    "chillout",
    "chill",
    "relax",
    "russian",
];

/// Russian filler stems that carry no genre meaning: "музыку", "немного".
const FILLER_STEMS: &[&str] = &["музык", "немног", "что-нибудь", "какую-нибудь"];

/// English filler words, matched exactly.
const FILLER_WORDS: &[&str] = &["some", "the", "a", "music"];

fn is_filler(word: &str) -> bool {
    FILLER_WORDS.contains(&word) || FILLER_STEMS.iter().any(|stem| word.starts_with(stem))
}

/// Translates genre words and tells genre requests apart from specific ones.
#[derive(Debug, Clone, Copy, Default)]
pub struct GenreDictionary;

impl GenreDictionary {
    /// Translates every known genre word to its English tag and keeps other words.
    /// Filler words are dropped.
    pub fn normalize(&self, text: &str) -> String {
        let mut tags: Vec<&str> = Vec::new();
        for word in text.split_whitespace().filter(|w| !is_filler(w)) {
            let tag = self.tag_for(word).unwrap_or(word);
            if tags.last() != Some(&tag) {
                tags.push(tag);
            }
        }
        tags.join(" ")
    }

    /// True when every meaningful word is a genre or mood, as in "русский рок" or
    /// "some jazz". Such requests suit an endless radio stream.
    pub fn is_genre(&self, text: &str) -> bool {
        let mut words = text.split_whitespace().filter(|w| !is_filler(w)).peekable();
        words.peek().is_some() && words.all(|w| self.tag_for(w).is_some())
    }

    fn tag_for<'a>(&self, word: &'a str) -> Option<&'a str> {
        if let Some(tag) = EN_TAGS.iter().find(|t| **t == word) {
            return Some(tag);
        }
        RU_STEMS
            .iter()
            .find(|(stem, _)| word.starts_with(stem))
            .map(|(_, tag)| *tag)
    }
}

#[cfg(test)]
mod tests {
    use super::GenreDictionary;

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
}
