//! Search providers of `web.search`. Each module builds its request and
//! parses its answer into [`Hit`]s; the parsers are tested on saved answers.

pub(crate) mod brave;
pub(crate) mod duckduckgo;
pub(crate) mod keys;
pub(crate) mod searxng;
pub(crate) mod tavily;

use crate::builtin::common::args::shorten;

/// Characters of a snippet kept per result.
const SNIPPET_CHARS: usize = 240;

/// One search result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hit {
    /// Page title.
    pub title: String,
    /// Page address.
    pub url: String,
    /// A short extract, possibly empty.
    pub snippet: String,
}

impl Hit {
    /// A result with squeezed whitespace and a short snippet; `None` when
    /// the title or the address is missing.
    pub(crate) fn new(title: &str, url: &str, snippet: &str) -> Option<Self> {
        let clean = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let (title, url) = (clean(title), url.trim().to_owned());
        if title.is_empty() || !(url.starts_with("https://") || url.starts_with("http://")) {
            return None;
        }
        Some(Self {
            title,
            url,
            snippet: shorten(&clean(snippet), SNIPPET_CHARS),
        })
    }
}

/// The results as a short numbered list for the model.
pub(crate) fn render(hits: &[Hit], provider: &str) -> String {
    let mut out = String::new();
    for (i, hit) in hits.iter().enumerate() {
        out.push_str(&format!("{}. {} <{}>\n", i + 1, hit.title, hit.url));
        if !hit.snippet.is_empty() {
            out.push_str(&format!("   {}\n", hit.snippet));
        }
    }
    out.push_str(&format!("(via {provider})"));
    out
}
