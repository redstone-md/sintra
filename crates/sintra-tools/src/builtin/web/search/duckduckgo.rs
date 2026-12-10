//! DuckDuckGo's HTML results page, the keyless fallback. Result links point
//! at a DuckDuckGo redirect that carries the target in `uddg`.

use super::Hit;
use sintra_shared::Locale;
use url::Url;

/// The HTML endpoint.
const ENDPOINT: &str = "https://html.duckduckgo.com/html/";

/// The request URL.
pub(crate) fn url(query: &str, locale: Locale) -> Url {
    let mut url = Url::parse(ENDPOINT).expect("the DuckDuckGo endpoint is a valid URL");
    url.query_pairs_mut().append_pair("q", query).append_pair(
        "kl",
        match locale {
            Locale::En => "us-en",
            Locale::Ru => "ru-ru",
        },
    );
    url
}

/// The organic results of a results page; ads are skipped.
pub(crate) fn parse(html: &str, max: usize) -> Vec<Hit> {
    let document = dom_query::Document::from(html);
    document
        .select("div.result")
        .iter()
        .filter(|result| !result.has_class("result--ad"))
        .filter_map(|result| {
            let link = result.select("a.result__a");
            let href = link.attr("href")?;
            let target = target(&href)?;
            Hit::new(
                &link.text(),
                &target,
                &result.select(".result__snippet").text(),
            )
        })
        .take(max)
        .collect()
}

/// The page a result link leads to.
fn target(href: &str) -> Option<String> {
    let absolute = if href.starts_with("//") {
        format!("https:{href}")
    } else {
        href.to_owned()
    };
    let url = Url::parse(&absolute).ok()?;
    if url
        .host_str()
        .is_some_and(|host| host.ends_with("duckduckgo.com"))
    {
        url.query_pairs()
            .find(|(key, _)| key == "uddg")
            .map(|(_, value)| value.into_owned())
    } else {
        Some(absolute)
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn a_results_page_becomes_hits_without_ads() {
        let hits = parse(include_str!("fixtures/duckduckgo.html"), 5);
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert_eq!(hits[0].url, "https://en.wikipedia.org/wiki/Tokyo");
        assert_eq!(hits[0].title, "Tokyo - Wikipedia");
        assert!(hits[0].snippet.contains("capital of Japan"));
        assert_eq!(
            hits[1].url,
            "https://www.japan.travel/en/destinations/kanto/tokyo/"
        );
    }
}
