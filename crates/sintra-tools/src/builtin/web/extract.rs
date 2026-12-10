//! Readable text of a fetched page: the article found by a Readability port,
//! or the whole body when no article stands out.

use dom_smoothie::{Config, Readability, TextMode};

/// Elements parsed at most, which bounds the work on a Raspberry Pi.
const MAX_ELEMENTS: usize = 30_000;

/// A page reduced to text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Readable {
    /// The page title, possibly empty.
    pub title: String,
    /// The text, with runs of blank lines and spaces squeezed.
    pub text: String,
}

/// The readable text of an HTML document at `url`.
pub(crate) fn readable_html(html: &str, url: &str) -> Readable {
    let config = Config {
        text_mode: TextMode::Formatted,
        strict_visibility: true,
        max_elements_to_parse: MAX_ELEMENTS,
        ..Config::default()
    };
    let article = Readability::new(html, Some(url), Some(config))
        .ok()
        .and_then(|mut reader| reader.parse().ok())
        .filter(|article| !article.text_content.trim().is_empty());
    match article {
        Some(article) => Readable {
            title: squeeze(&article.title),
            text: squeeze(&article.text_content),
        },
        None => {
            let document = dom_query::Document::from(html);
            Readable {
                title: squeeze(&document.select("title").text()),
                text: squeeze(&document.select("body").text()),
            }
        }
    }
}

/// Trims every line, collapses inner spaces and keeps at most one blank
/// line between paragraphs.
pub(crate) fn squeeze(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut blank = false;
    for line in text.lines() {
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            blank = !out.is_empty();
            continue;
        }
        if !out.is_empty() {
            out.push_str(if blank { "\n\n" } else { "\n" });
        }
        out.push_str(&line);
        blank = false;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{readable_html, squeeze};

    #[test]
    fn the_article_is_kept_and_the_chrome_dropped() {
        let html = include_str!("fixtures/article.html");
        let page = readable_html(html, "https://news.example.org/pi");
        assert_eq!(page.title, "Raspberry Pi 4 runs a voice assistant");
        assert!(
            page.text.contains("Sintra answers in under a second"),
            "{}",
            page.text
        );
        assert!(
            !page.text.contains("Subscribe to our newsletter"),
            "{}",
            page.text
        );
        assert!(!page.text.contains("track()"), "{}", page.text);
    }

    #[test]
    fn whitespace_is_squeezed() {
        assert_eq!(squeeze("  a   b \n\n\n\n c\nd  "), "a b\n\nc\nd");
    }
}
