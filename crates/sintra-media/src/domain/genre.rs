//! Maps Russian and English genre and mood words to the English tags radio-browser
//! and Spotify search understand.

/// Case endings of a hard-stem noun: "джаз", "джаза", "джазом".
const NOUN: &[&str] = &["", "а", "у", "ом", "е", "ы", "ов"];
/// Endings of a feminine noun in -а after к: "классика", "классику".
const NOUN_KA: &[&str] = &["а", "у", "и", "ой", "е"];
/// Adjective endings: "джазовый", "джазовую", "русского".
const ADJ: &[&str] = &[
    "ый", "ий", "ой", "ая", "яя", "ое", "ее", "ую", "юю", "ые", "ие", "ого", "его", "ому", "ему",
    "ым", "им", "ых", "их", "ыми", "ими",
];
/// Indeclinable loanwords: "техно", "инди".
const FIXED: &[&str] = &[""];

/// Russian stems, the endings each may take and the English tag. Endings are listed
/// rather than matching any continuation, so "металлику", "технологию", "рокки",
/// "индийскую", "трансляцию" and "попурри" are not genres.
const RU_STEMS: &[(&str, &[&str], &str)] = &[
    ("джаз", NOUN, "jazz"),
    ("джазик", NOUN, "jazz"),
    ("джазов", ADJ, "jazz"),
    ("блюз", NOUN, "blues"),
    ("блюзов", ADJ, "blues"),
    ("рок", NOUN, "rock"),
    ("поп", FIXED, "pop"),
    ("попс", NOUN_KA, "pop"),
    ("классик", NOUN_KA, "classical"),
    ("классическ", ADJ, "classical"),
    ("электроник", NOUN_KA, "electronic"),
    ("электронн", ADJ, "electronic"),
    ("хипхоп", NOUN, "hip hop"),
    ("хип-хоп", NOUN, "hip hop"),
    ("рэп", NOUN, "rap"),
    ("метал", NOUN, "metal"),
    ("металл", NOUN, "metal"),
    ("панк", NOUN, "punk"),
    ("инди", FIXED, "indie"),
    ("лофи", FIXED, "lofi"),
    ("эмбиент", NOUN, "ambient"),
    ("техно", FIXED, "techno"),
    ("хаус", NOUN, "house"),
    ("транс", NOUN, "trance"),
    ("фонк", NOUN, "phonk"),
    ("фанк", NOUN, "funk"),
    ("соул", NOUN, "soul"),
    ("диско", FIXED, "disco"),
    ("регги", FIXED, "reggae"),
    ("кантри", FIXED, "country"),
    ("шансон", NOUN, "chanson"),
    ("чилл", FIXED, "chillout"),
    ("чиллаут", NOUN, "chillout"),
    ("чилаут", NOUN, "chillout"),
    ("релакс", NOUN, "relax"),
    ("спокойн", ADJ, "relax"),
    ("русск", ADJ, "russian"),
];

/// Two-word spellings joined before lookup, as speech recognizers split them.
const COMPOUNDS: &[(&str, &str)] = &[("хип хоп", "хипхоп")];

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

fn join_compounds(text: &str) -> String {
    let mut padded = format!(" {text} ");
    for (split, joined) in COMPOUNDS {
        padded = padded.replace(&format!(" {split} "), &format!(" {joined} "));
    }
    padded.trim().to_string()
}

/// Translates genre words and tells genre requests apart from specific ones.
#[derive(Debug, Clone, Copy, Default)]
pub struct GenreDictionary;

impl GenreDictionary {
    /// Translates every known genre word to its English tag and keeps other words.
    /// Filler words are dropped.
    pub fn normalize(&self, text: &str) -> String {
        let text = join_compounds(text);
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
        let text = join_compounds(text);
        let mut words = text.split_whitespace().filter(|w| !is_filler(w)).peekable();
        words.peek().is_some() && words.all(|w| self.tag_for(w).is_some())
    }

    fn tag_for<'a>(&self, word: &'a str) -> Option<&'a str> {
        if let Some(tag) = EN_TAGS.iter().find(|t| **t == word) {
            return Some(tag);
        }
        RU_STEMS
            .iter()
            .find(|(stem, endings, _)| {
                word.strip_prefix(stem)
                    .is_some_and(|ending| endings.contains(&ending))
            })
            .map(|(_, _, tag)| *tag)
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
}
