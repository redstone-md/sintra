//! A self-hosted SearXNG instance through its JSON API (`format=json` must
//! be enabled in its settings).

use super::Hit;
use serde::Deserialize;
use sintra_shared::Locale;
use url::Url;

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    results: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    #[serde(default)]
    title: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    content: String,
}

/// The search URL under the instance's base URL, or `None` when the base
/// URL does not parse.
pub(crate) fn url(base: &str, query: &str, locale: Locale) -> Option<Url> {
    let mut url = Url::parse(base.trim_end_matches('/')).ok()?;
    url.path_segments_mut().ok()?.pop_if_empty().push("search");
    url.query_pairs_mut()
        .append_pair("q", query)
        .append_pair("format", "json")
        .append_pair("language", language(locale));
    Some(url)
}

fn language(locale: Locale) -> &'static str {
    match locale {
        Locale::En => "en",
        Locale::Ru => "ru",
    }
}

/// The results of a JSON answer.
pub(crate) fn parse(body: &str, max: usize) -> Result<Vec<Hit>, String> {
    let answer: Answer = serde_json::from_str(body).map_err(|e| e.to_string())?;
    Ok(answer
        .results
        .iter()
        .filter_map(|item| Hit::new(&item.title, &item.url, &item.content))
        .take(max)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::{parse, url};
    use sintra_shared::Locale;

    #[test]
    fn an_answer_becomes_hits() {
        let hits = parse(include_str!("fixtures/searxng.json"), 5).unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].title, "Rust Programming Language");
        assert_eq!(hits[0].url, "https://www.rust-lang.org/");
        let built = url("https://searx.example.org/", "rust lang", Locale::Ru).unwrap();
        assert_eq!(
            built.as_str(),
            "https://searx.example.org/search?q=rust+lang&format=json&language=ru"
        );
    }
}
