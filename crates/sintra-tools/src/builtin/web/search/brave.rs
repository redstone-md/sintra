//! The Brave Search API; the key goes in `X-Subscription-Token`.

use super::Hit;
use serde::Deserialize;
use sintra_shared::Locale;
use url::Url;

/// The API endpoint.
const ENDPOINT: &str = "https://api.search.brave.com/res/v1/web/search";

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    web: Option<Web>,
}

#[derive(Deserialize)]
struct Web {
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
    description: String,
}

/// The request URL.
pub(crate) fn url(query: &str, locale: Locale, max: usize) -> Url {
    let mut url = Url::parse(ENDPOINT).expect("the Brave endpoint is a valid URL");
    url.query_pairs_mut()
        .append_pair("q", query)
        .append_pair("count", &max.to_string())
        .append_pair(
            "search_lang",
            match locale {
                Locale::En => "en",
                Locale::Ru => "ru",
            },
        )
        .append_pair("text_decorations", "false");
    url
}

/// The results of a JSON answer.
pub(crate) fn parse(body: &str, max: usize) -> Result<Vec<Hit>, String> {
    let answer: Answer = serde_json::from_str(body).map_err(|e| e.to_string())?;
    Ok(answer
        .web
        .map(|web| web.results)
        .unwrap_or_default()
        .iter()
        .filter_map(|item| Hit::new(&item.title, &item.url, &item.description))
        .take(max)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn an_answer_becomes_hits() {
        let hits = parse(include_str!("fixtures/brave.json"), 5).unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[1].url, "https://open-meteo.com/en/docs");
        assert!(hits[1].snippet.starts_with("Free weather API"));
        assert!(parse("{}", 5).unwrap().is_empty());
    }
}
