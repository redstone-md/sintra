//! Picks the search result whose title best matches what was asked.
//!
//! Search engines rank by popularity, so "9 грамм тень" can return another
//! song of the same artist first. Titles and queries are folded to ASCII
//! (`deunicode`), so "9 Грамм — Тень" and "9 Gramm - Ten" compare equal, and
//! the share of query words found in a title decides.

use crate::domain::source::Track;

/// Words in a title that usually mean a version nobody asked for, folded.
const UNWANTED: &[&str] = &[
    "cover",
    "kaver",
    "remix",
    "remiks",
    "karaoke",
    "minus",
    "instrumental",
    "nightcore",
    "slowed",
    "sped",
    "reaction",
    "live",
    "bootleg",
    "mashup",
];

/// Score lost per unwanted word the query did not ask for: more than a
/// missing artist name, so an original titled only by the song still beats
/// a cover that repeats the artist.
const UNWANTED_PENALTY: f32 = 0.5;

/// Query words that say nothing about the title, folded.
const QUERY_FILLER: &[&str] = &["pesniu", "pesnia", "trek", "song", "track", "by"];

/// Lowercase ASCII words of `text`: ё is е, Cyrillic is transliterated and
/// punctuation separates words.
pub fn fold(text: &str) -> Vec<String> {
    let ascii = deunicode::deunicode(&text.to_lowercase().replace('ё', "е"));
    ascii
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// How well `title` answers `query`: the share of query words in the title,
/// less a penalty for covers, remixes and the like the query did not ask for.
pub fn score(query: &[String], title: &str) -> f32 {
    let words: Vec<String> = query
        .iter()
        .filter(|w| !QUERY_FILLER.contains(&w.as_str()))
        .cloned()
        .collect();
    if words.is_empty() {
        return 0.0;
    }
    let title = fold(title);
    let found = words.iter().filter(|w| title.contains(w)).count();
    let unwanted = UNWANTED
        .iter()
        .filter(|u| title.iter().any(|t| t == *u) && !words.iter().any(|w| w == *u))
        .count();
    found as f32 / words.len() as f32 - UNWANTED_PENALTY * unwanted as f32
}

/// The tracks best match first; equal scores keep the search engine's order.
pub fn rank(query: &str, mut tracks: Vec<Track>) -> Vec<Track> {
    let words = fold(query);
    let mut scored: Vec<(f32, Track)> = tracks
        .drain(..)
        .map(|t| (score(&words, &t.title), t))
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.into_iter().map(|(_, t)| t).collect()
}

#[cfg(test)]
mod tests {
    use super::rank;
    use crate::domain::query::SourceKind;
    use crate::domain::source::Track;

    fn track(title: &str) -> Track {
        Track {
            title: title.into(),
            source: SourceKind::SoundCloud,
            locator: format!("https://x/{title}"),
            live: false,
        }
    }

    #[test]
    fn the_title_matching_every_word_wins_across_scripts() {
        let found = vec![
            track("9 Gramm — Вдаль"),
            track("9 Грамм - Тень (cover)"),
            track("9 GRAMM - Ten'"),
            track("Тень"),
        ];
        let ranked = rank("9 грамм тень", found);
        assert_eq!(ranked[0].title, "9 GRAMM - Ten'");
        assert_eq!(ranked[1].title, "9 Gramm — Вдаль");
    }

    #[test]
    fn an_original_beats_a_cover_naming_the_artist() {
        let found = vec![
            track("Branime - Never Gonna Give You Up (Rick Astley Cover)"),
            track("Never Gonna Give You Up"),
        ];
        let ranked = rank("Rick Astley - Never Gonna Give You Up", found);
        assert_eq!(ranked[0].title, "Never Gonna Give You Up");
    }

    #[test]
    fn equal_scores_keep_the_engine_order() {
        let ranked = rank("jazz", vec![track("A"), track("B")]);
        assert_eq!(ranked[0].title, "A");
    }
}
