//! Word matching shared by the stores: search terms for recall and the
//! similarity that merges a repeated fact.

use std::collections::BTreeSet;

/// Most terms taken from one query.
const MAX_TERMS: usize = 12;

/// Words too common to tell facts apart.
const STOPWORDS: &[&str] = &[
    "the",
    "and",
    "for",
    "are",
    "was",
    "you",
    "your",
    "what",
    "who",
    "how",
    "that",
    "this",
    "with",
    "have",
    "has",
    "from",
    "about",
    "my",
    "me",
    "что",
    "как",
    "это",
    "кто",
    "где",
    "мне",
    "меня",
    "мой",
    "моя",
    "мое",
    "мои",
    "мою",
    "моей",
    "моего",
    "тебя",
    "тебе",
    "для",
    "или",
    "так",
    "там",
    "ещё",
    "еще",
    "уже",
    "есть",
    "был",
    "была",
    "было",
    "про",
    "все",
    "всё",
    "нас",
    "вас",
    "его",
    "она",
    "они",
    "ты",
    "вы",
    "знаешь",
    "помнишь",
    "скажи",
    "tell",
    "know",
    "remember",
    "запомни",
];

/// Lowercase words of `text`, `ё` folded to `е`, punctuation dropped.
pub fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace('ё', "е")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// A crude stem: inflected Russian and English forms of a word share it,
/// so "Казани" finds "Казань" and "cats" finds "cat".
pub fn stem(word: &str) -> String {
    let n = word.chars().count();
    let keep = match n {
        0..=3 => n,
        4..=6 => n - 1,
        _ => n - 2,
    };
    word.chars().take(keep).collect()
}

/// Prefixes to search for: stems of the meaningful words of `query`.
pub fn search_terms(query: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    words(query)
        .into_iter()
        .filter(|w| w.chars().count() >= 3 && !STOPWORDS.contains(&w.as_str()))
        .map(|w| stem(&w))
        .filter(|s| seen.insert(s.clone()))
        .take(MAX_TERMS)
        .collect()
}

/// How many of `terms` start a word of `text`.
pub fn score(text: &str, terms: &[String]) -> usize {
    let words = words(text);
    terms
        .iter()
        .filter(|term| words.iter().any(|w| w.starts_with(term.as_str())))
        .count()
}

/// Whether two facts say the same thing: equal stem sets, or one holds
/// nearly all of the other's.
pub fn same_statement(a: &str, b: &str) -> bool {
    let set = |text: &str| -> BTreeSet<String> { words(text).iter().map(|w| stem(w)).collect() };
    let (a, b) = (set(a), set(b));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let shared = a.intersection(&b).count();
    let union = a.union(&b).count();
    // Jaccard of at least 0.8 over stems: "Allergic to nuts" and "allergic
    // to nuts!" merge, "Likes tea" and "Hates tea" do not.
    shared * 5 >= union * 4
}
