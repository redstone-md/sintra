//! Downloads one page for `web.fetch` behind the address guard: no proxy, a
//! guarded resolver, redirects followed by hand and checked at every hop, a
//! byte cap, a time limit and a content-type allowlist.

use super::guard::{Refusal, check_url};
use super::resolver::GuardedResolver;
use crate::builtin::common::http::read_capped;
use reqwest::header::{ACCEPT, CONTENT_TYPE, LOCATION};
use sintra_shared::DomainError;
use std::time::Duration;
use url::Url;

/// Redirects followed before giving up.
const MAX_REDIRECTS: usize = 5;

/// What kind of document a page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// HTML or XHTML, reduced to its readable text.
    Html,
    /// Plain text, Markdown, JSON, XML or CSV, returned as it is.
    Text,
}

/// A downloaded page.
#[derive(Debug)]
pub(crate) struct Page {
    /// The address after redirects.
    pub url: Url,
    /// Its kind.
    pub kind: Kind,
    /// The body, decoded as UTF-8.
    pub body: String,
    /// Whether the body was cut at the byte cap.
    pub cut: bool,
}

/// The client of `web.fetch`.
pub(crate) struct Fetcher {
    client: reqwest::Client,
}

impl Fetcher {
    /// Builds the guarded client. It ignores proxy settings: a proxy would
    /// resolve names itself, out of the guard's sight.
    pub(crate) fn new() -> Result<Self, DomainError> {
        let client = reqwest::Client::builder()
            .user_agent(concat!(
                "Mozilla/5.0 (compatible; Sintra/",
                env!("CARGO_PKG_VERSION"),
                ")"
            ))
            .no_proxy()
            .dns_resolver(GuardedResolver)
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .build()
            .map_err(|_| DomainError::unavailable("cannot build the fetch client"))?;
        Ok(Self { client })
    }

    /// Fetches `url` within `timeout`, reading at most `max_bytes`.
    pub(crate) async fn fetch(
        &self,
        url: Url,
        max_bytes: usize,
        timeout: Duration,
    ) -> Result<Page, DomainError> {
        tokio::time::timeout(timeout, self.follow(url, max_bytes))
            .await
            .map_err(|_| DomainError::unavailable("the page took too long to load"))?
    }

    async fn follow(&self, mut url: Url, max_bytes: usize) -> Result<Page, DomainError> {
        check_url(&url).map_err(refused)?;
        for _ in 0..=MAX_REDIRECTS {
            let response = self
                .client
                .get(url.clone())
                .header(
                    ACCEPT,
                    "text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.5",
                )
                .send()
                .await
                .map_err(|e| unreachable_page(&url, &e))?;
            let status = response.status();
            if status.is_redirection() {
                let location = response
                    .headers()
                    .get(LOCATION)
                    .and_then(|value| value.to_str().ok())
                    .ok_or_else(|| DomainError::unavailable("a redirect without a target"))?;
                url = next_hop(&url, location).map_err(refused)?;
                continue;
            }
            if !status.is_success() {
                return Err(DomainError::unavailable(format!(
                    "the page answered with HTTP status {}",
                    status.as_u16()
                )));
            }
            let content_type = response
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            let kind = kind_of(content_type.as_deref()).ok_or_else(|| {
                DomainError::invalid(format!(
                    "{} is not a text page",
                    content_type.as_deref().unwrap_or("this content")
                ))
            })?;
            let (body, cut) = read_capped(response, max_bytes)
                .await
                .map_err(|failure| failure.into_error("the page"))?;
            return Ok(Page {
                url,
                kind,
                body: String::from_utf8_lossy(&body).into_owned(),
                cut,
            });
        }
        Err(DomainError::unavailable("too many redirects"))
    }
}

/// The target of a redirect from `current`, checked like the first link.
pub(crate) fn next_hop(current: &Url, location: &str) -> Result<Url, Refusal> {
    let next = current.join(location).map_err(|_| Refusal::NoHost)?;
    check_url(&next)?;
    Ok(next)
}

/// The kind of a `Content-Type`; `None` for types that are not text. A
/// missing type is treated as HTML, which also reads plain text.
pub(crate) fn kind_of(content_type: Option<&str>) -> Option<Kind> {
    let Some(content_type) = content_type else {
        return Some(Kind::Html);
    };
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match mime.as_str() {
        "text/html" | "application/xhtml+xml" => Some(Kind::Html),
        "text/plain"
        | "text/markdown"
        | "text/csv"
        | "text/xml"
        | "application/json"
        | "application/xml"
        | "application/rss+xml"
        | "application/atom+xml" => Some(Kind::Text),
        _ => None,
    }
}

fn refused(refusal: Refusal) -> DomainError {
    DomainError::invalid(refusal.message())
}

fn unreachable_page(url: &Url, error: &reqwest::Error) -> DomainError {
    let host = url.host_str().unwrap_or_default();
    // The resolver's refusal is the root cause; name it plainly.
    let private = std::iter::successors(Some(error as &dyn std::error::Error), |e| e.source())
        .any(|e| e.to_string().contains("private address"));
    if private {
        DomainError::invalid(Refusal::Private.message())
    } else if error.is_timeout() {
        DomainError::unavailable(format!("{host} took too long to answer"))
    } else {
        DomainError::unavailable(format!("{host} cannot be reached"))
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, kind_of, next_hop};
    use crate::builtin::web::guard::Refusal;
    use url::Url;

    #[test]
    fn a_redirect_to_a_private_address_is_refused() {
        let start = Url::parse("https://example.org/a/b").unwrap();
        assert_eq!(
            next_hop(&start, "/c").unwrap().as_str(),
            "https://example.org/c"
        );
        assert_eq!(
            next_hop(&start, "http://169.254.169.254/latest"),
            Err(Refusal::Private)
        );
        assert_eq!(
            next_hop(&start, "http://[::1]:8080/"),
            Err(Refusal::Private)
        );
        assert_eq!(next_hop(&start, "file:///etc/passwd"), Err(Refusal::Scheme));
    }

    #[test]
    fn only_text_content_types_are_read() {
        assert_eq!(kind_of(Some("text/html; charset=utf-8")), Some(Kind::Html));
        assert_eq!(kind_of(Some("application/json")), Some(Kind::Text));
        assert_eq!(kind_of(Some("image/png")), None);
        assert_eq!(kind_of(Some("application/octet-stream")), None);
    }
}
