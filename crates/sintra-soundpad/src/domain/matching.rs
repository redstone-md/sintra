//! Finding a sound by what someone said or typed: exact names first, then
//! the same name in the other script, then words and small typos.

use super::entry::SoundEntry;
use super::name::{fold, latin};

/// Lowest score a name must reach to be played: a near miss such as
/// "брух" for "bruh" passes, an unrelated word does not.
pub const RESOLVE_MIN: f32 = 0.68;
/// Weight of a tag hit against a name hit; tags only help searches.
const TAG_WEIGHT: f32 = 0.7;
/// Shortest query read as the start of a longer name.
const MIN_PREFIX: usize = 3;

/// A text in the forms names are compared in.
struct Forms {
    folded: String,
    latin: String,
    compact: String,
}

impl Forms {
    fn of(text: &str) -> Self {
        let latin = latin(text);
        Self {
            folded: fold(text),
            compact: latin.replace(' ', ""),
            latin,
        }
    }
}

/// How well `query` names `candidate`, from 0 to 1.
fn score(query: &Forms, candidate: &Forms) -> f32 {
    if query.compact.is_empty() || candidate.compact.is_empty() {
        return 0.0;
    }
    if query.folded == candidate.folded {
        return 1.0;
    }
    if query.compact == candidate.compact {
        return 0.95;
    }
    let words: Vec<&str> = candidate.latin.split(' ').collect();
    if query.latin.split(' ').all(|w| words.contains(&w)) {
        return 0.85;
    }
    if query.compact.chars().count() >= MIN_PREFIX && candidate.compact.starts_with(&query.compact)
    {
        return 0.8;
    }
    let similar = strsim::jaro_winkler(&query.compact, &candidate.compact) as f32;
    if similar >= 0.85 { similar * 0.8 } else { 0.0 }
}

/// A sound and how well it matched.
#[derive(Debug, Clone, Copy)]
pub struct Match<'a> {
    /// The sound.
    pub entry: &'a SoundEntry,
    /// From 0 to 1.
    pub score: f32,
}

/// Every sound `query` matches, best first; tags count when `with_tags`.
pub fn rank<'a>(query: &str, entries: &'a [SoundEntry], with_tags: bool) -> Vec<Match<'a>> {
    let query = Forms::of(query);
    let mut matches: Vec<Match<'a>> = entries
        .iter()
        .filter_map(|entry| {
            let by_name = entry
                .names()
                .map(|name| score(&query, &Forms::of(name)))
                .fold(0.0, f32::max);
            let by_tag = if with_tags {
                entry
                    .tags
                    .iter()
                    .map(|tag| score(&query, &Forms::of(tag)) * TAG_WEIGHT)
                    .fold(0.0, f32::max)
            } else {
                0.0
            };
            let score = by_name.max(by_tag);
            (score > 0.0).then_some(Match { entry, score })
        })
        .collect();
    matches.sort_by(|a, b| b.score.total_cmp(&a.score));
    matches
}

/// The sound `query` names, if one matches well enough to play.
pub fn resolve<'a>(query: &str, entries: &'a [SoundEntry]) -> Option<&'a SoundEntry> {
    rank(query, entries, false)
        .into_iter()
        .next()
        .filter(|m| m.score >= RESOLVE_MIN)
        .map(|m| m.entry)
}

#[cfg(test)]
mod tests {
    use super::{rank, resolve};
    use crate::domain::entry::SoundEntry;

    fn entry(id: &str, name: &str, aliases: &[&str], tags: &[&str]) -> SoundEntry {
        let words = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
        SoundEntry {
            id: id.into(),
            name: name.into(),
            aliases: words(aliases),
            tags: words(tags),
            file: format!("{id}.mp3"),
            source: Default::default(),
            url: None,
            licence: None,
            attribution: None,
            duration_ms: 0,
            loudness_db: None,
            trimmed: false,
            added: None,
        }
    }

    /// Spoken Russian, typed English, the other script and small typos
    /// all find the same sound; an unrelated word finds none.
    #[test]
    fn names_resolve_across_languages_scripts_and_typos() {
        let pad = [
            entry(
                "ba-dum-tss",
                "ba dum tss",
                &["бадум-тсс", "rimshot"],
                &["joke"],
            ),
            entry(
                "sad-trombone",
                "sad trombone",
                &["грустный тромбон"],
                &["fail"],
            ),
            entry("bruh", "bruh", &[], &[]),
            entry("laugh", "смех", &["laugh"], &[]),
        ];
        let id = |query: &str| resolve(query, &pad).map(|e| e.id.as_str());
        assert_eq!(id("Бадум тсс"), Some("ba-dum-tss"));
        assert_eq!(id("badum-tss"), Some("ba-dum-tss"));
        assert_eq!(id("бадумтсс"), Some("ba-dum-tss"));
        assert_eq!(id("тромбон"), Some("sad-trombone"));
        assert_eq!(id("брух"), Some("bruh"));
        assert_eq!(id("smekh"), Some("laugh"));
        assert_eq!(id("laugh"), Some("laugh"));
        assert_eq!(id("мяу"), None);
        assert_eq!(id("fail"), None, "tags do not play");
        assert_eq!(rank("fail", &pad, true)[0].entry.id, "sad-trombone");
    }
}
