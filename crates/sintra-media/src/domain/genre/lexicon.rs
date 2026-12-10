//! Genre, modifier and filler words in Russian and English.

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
/// "индийскую", "трансляцию" and "попурри" are not genres. Synonyms share a tag:
/// "реп", "рэп" and "хип-хоп" all mean the radio tag "hip hop".
pub(super) const RU_STEMS: &[(&str, &[&str], &str)] = &[
    ("джаз", NOUN, "jazz"),
    ("джазик", NOUN, "jazz"),
    ("джазов", ADJ, "jazz"),
    ("блюз", NOUN, "blues"),
    ("блюзов", ADJ, "blues"),
    ("рок", NOUN, "rock"),
    ("поп", FIXED, "pop"),
    ("попс", NOUN_KA, "pop"),
    ("электроник", NOUN_KA, "electronic"),
    ("электронн", ADJ, "electronic"),
    ("хипхоп", NOUN, "hip hop"),
    ("хип-хоп", NOUN, "hip hop"),
    ("рэп", NOUN, "hip hop"),
    ("реп", NOUN, "hip hop"),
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

/// English genre and mood words and the tag each stands for.
pub(super) const EN_TAGS: &[(&str, &str)] = &[
    ("jazz", "jazz"),
    ("blues", "blues"),
    ("rock", "rock"),
    ("pop", "pop"),
    ("classical", "classical"),
    ("electronic", "electronic"),
    ("hiphop", "hip hop"),
    ("hip-hop", "hip hop"),
    ("rap", "hip hop"),
    ("metal", "metal"),
    ("punk", "punk"),
    ("indie", "indie"),
    ("lofi", "lofi"),
    ("lo-fi", "lofi"),
    ("ambient", "ambient"),
    ("techno", "techno"),
    ("house", "house"),
    ("trance", "trance"),
    ("phonk", "phonk"),
    ("funk", "funk"),
    ("soul", "soul"),
    ("disco", "disco"),
    ("reggae", "reggae"),
    ("country", "country"),
    ("chillout", "chillout"),
    ("chill", "chillout"),
    ("relax", "relax"),
    ("russian", "russian"),
];

/// Two-word spellings joined before lookup, as speech recognizers and people
/// split them.
pub(super) const COMPOUNDS: &[(&str, &str)] = &[
    ("хип хоп", "хипхоп"),
    ("hip hop", "hiphop"),
    ("lo fi", "lofi"),
    ("old school", "oldschool"),
    ("олд скул", "олдскул"),
];

/// What a modifier asks of a genre: its age or popularity rather than the
/// genre itself. Radio tags rarely carry it, so most combinations become a
/// catalogue search for a mix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    /// "классика", "classics", "old school", "старый".
    Classics,
    /// "хиты", "hits", "лучшее".
    Hits,
    /// "90-х", "90s", "нулевых".
    Decade(&'static str),
}

impl Modifier {
    /// The English words a search for a mix uses.
    pub fn phrase(self) -> &'static str {
        match self {
            Self::Classics => "classic",
            Self::Hits => "best",
            Self::Decade(decade) => decade,
        }
    }
}

/// Russian modifier stems with their endings.
const RU_MODIFIERS: &[(&str, &[&str], Modifier)] = &[
    ("олдскул", NOUN, Modifier::Classics),
    ("олд-скул", NOUN, Modifier::Classics),
    ("стар", ADJ, Modifier::Classics),
    ("хит", NOUN, Modifier::Hits),
    ("лучш", ADJ, Modifier::Hits),
    ("нулев", ADJ, Modifier::Decade("2000s")),
    ("девяност", ADJ, Modifier::Decade("90s")),
    ("восьмидесят", ADJ, Modifier::Decade("80s")),
    ("семидесят", ADJ, Modifier::Decade("70s")),
    ("шестидесят", ADJ, Modifier::Decade("60s")),
];

/// English modifier words.
const EN_MODIFIERS: &[(&str, Modifier)] = &[
    ("classic", Modifier::Classics),
    ("classics", Modifier::Classics),
    ("oldschool", Modifier::Classics),
    ("old", Modifier::Classics),
    ("hits", Modifier::Hits),
    ("best", Modifier::Hits),
];

/// Decades written with digits: "90s", "90-х", "90х", "2000s".
const DECADES: &[(&str, &str)] = &[
    ("60", "60s"),
    ("70", "70s"),
    ("80", "80s"),
    ("90", "90s"),
    ("2000", "2000s"),
];
const DECADE_SUFFIXES: &[&str] = &["s", "'s", "х", "-х", "ые", "-е", "ых", "-ых"];

/// Russian filler stems that carry no genre meaning: "музыку", "немного".
const FILLER_STEMS: &[&str] = &["музык", "немног", "что-нибудь", "какую-нибудь", "что-то"];

/// English filler words, matched exactly.
const FILLER_WORDS: &[&str] = &[
    "some",
    "the",
    "a",
    "music",
    "something",
    "anything",
    "songs",
    "song",
    "track",
    "tracks",
    "песню",
    "песни",
    "песенку",
    "трек",
    "треки",
    "чего-нибудь",
];

/// The part a word plays in a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Role {
    /// No meaning for the request: "музыку", "some".
    Filler,
    /// A genre or mood with its radio tag.
    Tag(&'static str),
    /// "классика": the classical genre alone, a modifier next to another genre.
    Classic,
    /// An age or popularity word.
    Modifier(Modifier),
    /// Anything else: part of an artist or title.
    Other,
}

fn stem_match<T: Copy>(word: &str, table: &[(&str, &[&str], T)]) -> Option<T> {
    table
        .iter()
        .find(|(stem, endings, _)| {
            word.strip_prefix(stem)
                .is_some_and(|ending| endings.contains(&ending))
        })
        .map(|(_, _, value)| *value)
}

fn decade(word: &str) -> Option<&'static str> {
    DECADES.iter().find_map(|(digits, decade)| {
        let rest = word.strip_prefix(digits)?;
        DECADE_SUFFIXES.contains(&rest).then_some(*decade)
    })
}

/// The role of one lowercase word.
pub(super) fn role(word: &str) -> Role {
    if FILLER_WORDS.contains(&word) || FILLER_STEMS.iter().any(|stem| word.starts_with(stem)) {
        return Role::Filler;
    }
    if word == "classical" {
        return Role::Tag("classical");
    }
    if stem_match(word, &[("классик", NOUN_KA, ()), ("классическ", ADJ, ())]).is_some()
    {
        return Role::Classic;
    }
    if let Some((_, tag)) = EN_TAGS.iter().find(|(w, _)| *w == word) {
        return Role::Tag(tag);
    }
    if let Some(tag) = stem_match(word, RU_STEMS) {
        return Role::Tag(tag);
    }
    if let Some((_, modifier)) = EN_MODIFIERS.iter().find(|(w, _)| *w == word) {
        return Role::Modifier(*modifier);
    }
    if let Some(modifier) = stem_match(word, RU_MODIFIERS) {
        return Role::Modifier(modifier);
    }
    decade(word).map_or(Role::Other, |d| Role::Modifier(Modifier::Decade(d)))
}

/// Lowercases, maps ё to е and joins two-word spellings.
pub(super) fn prepare(text: &str) -> String {
    let lower = text.to_lowercase().replace('ё', "е");
    let mut padded = format!(
        " {} ",
        lower.split_whitespace().collect::<Vec<_>>().join(" ")
    );
    for (split, joined) in COMPOUNDS {
        padded = padded.replace(&format!(" {split} "), &format!(" {joined} "));
    }
    padded.trim().to_string()
}
