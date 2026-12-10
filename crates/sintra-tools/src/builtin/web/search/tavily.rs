//! The Tavily search API; the key goes in a bearer `Authorization` header.

use super::Hit;
use serde::Deserialize;
use serde_json::{Value, json};

/// The API endpoint.
pub(crate) const ENDPOINT: &str = "https://api.tavily.com/search";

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

/// The JSON request body.
pub(crate) fn body(query: &str, max: usize) -> Value {
    json!({ "query": query, "max_results": max, "search_depth": "basic" })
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
    use super::parse;

    #[test]
    fn an_answer_becomes_hits() {
        let hits = parse(include_str!("fixtures/tavily.json"), 1).unwrap();
        assert_eq!(hits.len(), 1, "capped at max");
        assert_eq!(hits[0].title, "Москва — Википедия");
    }
}
