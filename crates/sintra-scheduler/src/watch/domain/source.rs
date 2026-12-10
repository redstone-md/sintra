//! What a watch reads: an address, request headers and the part to keep.

use crate::watch::domain::error::WatchError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// Longest address.
const MAX_URL_CHARS: usize = 2_000;
/// Longest JSON pointer, selector or pattern.
const MAX_PATH_CHARS: usize = 300;
/// Most request headers.
const MAX_HEADERS: usize = 8;
/// Longest header value.
const MAX_HEADER_CHARS: usize = 2_000;
/// Headers the client sets itself; a watch may not replace them.
const RESERVED_HEADERS: [&str; 5] = [
    "host",
    "content-length",
    "connection",
    "cookie",
    "proxy-authorization",
];

/// Which part of the response a watch compares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "path", rename_all = "snake_case")]
pub enum Extract {
    /// The readable text of the page.
    Text,
    /// The value at an RFC 6901 JSON pointer, such as `/match/moves`.
    Json(String),
    /// The text of the elements a CSS selector matches.
    Css(String),
    /// The first match of a regular expression, or its first group.
    Regex(String),
}

impl Extract {
    /// The extraction from at most one of the three paths; none means the
    /// whole text.
    pub fn from_parts(
        json_pointer: Option<&str>,
        selector: Option<&str>,
        regex: Option<&str>,
    ) -> Result<Self, WatchError> {
        let extract = match (json_pointer, selector, regex) {
            (None, None, None) => return Ok(Self::Text),
            (Some(pointer), None, None) => Self::Json(pointer.trim().to_owned()),
            (None, Some(selector), None) => Self::Css(selector.trim().to_owned()),
            (None, None, Some(pattern)) => Self::Regex(pattern.to_owned()),
            _ => {
                return Err(WatchError::Invalid(
                    "give at most one of json_pointer, selector and regex".into(),
                ));
            }
        };
        extract.validate()?;
        Ok(extract)
    }

    fn validate(&self) -> Result<(), WatchError> {
        let (name, path) = match self {
            Self::Text => return Ok(()),
            Self::Json(pointer) if !pointer.is_empty() && !pointer.starts_with('/') => {
                return Err(WatchError::Invalid(
                    "json_pointer starts with / (RFC 6901), e.g. /match/moves".into(),
                ));
            }
            Self::Json(pointer) => ("json_pointer", pointer),
            Self::Css(selector) => ("selector", selector),
            Self::Regex(pattern) => ("regex", pattern),
        };
        let empty = path.trim().is_empty() && !matches!(self, Self::Json(_));
        if empty || path.chars().count() > MAX_PATH_CHARS {
            return Err(WatchError::Invalid(format!(
                "{name} must have 1 to {MAX_PATH_CHARS} characters"
            )));
        }
        Ok(())
    }
}

/// A header value. It may hold a token, so it never shows in logs.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HeaderValue(String);

impl HeaderValue {
    /// The value, for the request only.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for HeaderValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[hidden]")
    }
}

/// The request a watch repeats: a GET of `url` with `headers`, or a read
/// of the open browser tab `tab`, whose address `url` was when the watch was
/// made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// An `http` or `https` address; the reader refuses private ones.
    pub url: String,
    /// Extra request headers by lowercase name, such as `authorization`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, HeaderValue>,
    /// The part compared between checks.
    pub extract: Extract,
    /// The built-in browser's tab to read instead of fetching `url`, such
    /// as `t1`: a page that only a signed-in, scripted browser shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab: Option<String>,
}

impl Source {
    /// A checked source.
    pub fn new(
        url: &str,
        headers: impl IntoIterator<Item = (String, String)>,
        extract: Extract,
    ) -> Result<Self, WatchError> {
        let url = url.trim();
        let scheme = url.split_once("://").map(|(s, _)| s.to_ascii_lowercase());
        if !matches!(scheme.as_deref(), Some("http" | "https")) || url.len() > MAX_URL_CHARS {
            return Err(WatchError::Invalid(format!(
                "url must be an http(s) address of at most {MAX_URL_CHARS} characters"
            )));
        }
        let mut checked = BTreeMap::new();
        for (name, value) in headers {
            let name = name.trim().to_ascii_lowercase();
            let token = !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b));
            if !token || RESERVED_HEADERS.contains(&name.as_str()) {
                return Err(WatchError::Invalid(format!(
                    "header {name:?} is not allowed"
                )));
            }
            if value.len() > MAX_HEADER_CHARS || value.contains(['\r', '\n']) {
                return Err(WatchError::Invalid(format!(
                    "header {name} needs a single-line value of at most {MAX_HEADER_CHARS} bytes"
                )));
            }
            checked.insert(name, HeaderValue(value));
        }
        if checked.len() > MAX_HEADERS {
            return Err(WatchError::Invalid(format!(
                "at most {MAX_HEADERS} headers"
            )));
        }
        Ok(Self {
            url: url.to_owned(),
            headers: checked,
            extract,
            tab: None,
        })
    }

    /// The same source read from the browser tab `tab` instead of fetched.
    pub fn in_tab(self, tab: impl Into<String>) -> Self {
        Self {
            tab: Some(tab.into()),
            ..self
        }
    }

    /// Where the watch reads, for people and notes: the address without its
    /// query, and the browser tab when it reads one.
    pub fn place(&self) -> String {
        match &self.tab {
            Some(tab) => format!("{} (browser tab {tab})", self.shown_url()),
            None => self.shown_url().to_owned(),
        }
    }

    /// The address without its query, which may carry a token, for people
    /// and the dashboard.
    pub fn shown_url(&self) -> &str {
        self.url.split(['?', '#']).next().unwrap_or(&self.url)
    }
}

#[cfg(test)]
mod tests {
    use super::{Extract, Source};

    #[test]
    fn a_source_takes_one_extraction_and_safe_headers() {
        assert_eq!(
            Extract::from_parts(Some("/match/moves"), None, None),
            Ok(Extract::Json("/match/moves".into()))
        );
        assert!(Extract::from_parts(Some("match"), None, None).is_err());
        assert!(Extract::from_parts(Some("/a"), Some("#b"), None).is_err());
        let auth = || [("Authorization".to_owned(), "Bearer t".to_owned())];
        let source =
            Source::new("https://chess.example/api?room=1", auth(), Extract::Text).unwrap();
        assert_eq!(source.shown_url(), "https://chess.example/api");
        assert!(
            format!("{source:?}").contains("[hidden]"),
            "no token in logs"
        );
        assert!(Source::new("file:///etc/passwd", [], Extract::Text).is_err());
        let host = [("Host".to_owned(), "x".to_owned())];
        assert!(Source::new("https://a.example", host, Extract::Text).is_err());
    }
}
