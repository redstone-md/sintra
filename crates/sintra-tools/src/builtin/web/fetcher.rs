//! Sends one request for `web.fetch`, `http.request` and watches behind the
//! address guard: no proxy, a guarded resolver, redirects followed by hand
//! and checked at every hop, a byte cap, a time limit and a content-type
//! allowlist.

use super::guard::{Refusal, check_url};
use super::resolver::GuardedResolver;
use crate::builtin::common::http::read_capped;
use reqwest::Method;
use reqwest::header::{ACCEPT, CONTENT_TYPE, HeaderName, HeaderValue, LOCATION};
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

/// A request through the guarded client. Only GET follows redirects: a
/// redirected POST would have to be replayed or turned into a GET, and
/// either surprises the caller.
#[derive(Debug, Clone)]
pub(crate) struct Request {
    /// GET, POST, PUT, PATCH or DELETE.
    pub method: Method,
    /// The first address.
    pub url: Url,
    /// Extra headers by name. Values may hold tokens: never logged.
    pub headers: Vec<(String, String)>,
    /// The body, for methods that send one.
    pub body: Option<String>,
}

impl Request {
    /// A plain GET of `url`.
    pub(crate) fn get(url: Url) -> Self {
        Self {
            method: Method::GET,
            url,
            headers: Vec::new(),
            body: None,
        }
    }
}

/// A downloaded page.
#[derive(Debug)]
pub(crate) struct Page {
    /// The address after redirects.
    pub url: Url,
    /// The HTTP status.
    pub status: u16,
    /// Its kind.
    pub kind: Kind,
    /// The body, decoded as UTF-8.
    pub body: String,
    /// Whether the body was cut at the byte cap.
    pub cut: bool,
}

/// An answer of any type, as bytes.
#[derive(Debug)]
pub(crate) struct Raw {
    /// The address after redirects.
    pub url: Url,
    /// The HTTP status.
    pub status: u16,
    /// The `Content-Type`, if any.
    pub content_type: Option<String>,
    /// At most the byte cap of the body.
    pub body: Vec<u8>,
    /// Whether the body was cut at the byte cap.
    pub cut: bool,
}

/// The client of `web.fetch`, `http.request` and watches.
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

    /// GETs `url` within `timeout`, reading at most `max_bytes`; a status
    /// other than success is an error.
    pub(crate) async fn fetch(
        &self,
        url: Url,
        max_bytes: usize,
        timeout: Duration,
    ) -> Result<Page, DomainError> {
        self.fetch_request(Request::get(url), max_bytes, timeout)
            .await
    }

    /// Sends `request` like [`Self::fetch`]: only a success is a page.
    pub(crate) async fn fetch_request(
        &self,
        request: Request,
        max_bytes: usize,
        timeout: Duration,
    ) -> Result<Page, DomainError> {
        let page = self.send(request, max_bytes, timeout).await?;
        if (200..300).contains(&page.status) {
            Ok(page)
        } else {
            Err(DomainError::unavailable(format!(
                "the page answered with HTTP status {}",
                page.status
            )))
        }
    }

    /// Sends `request` and returns the answer whatever its status, so an
    /// API's error body reaches the caller.
    pub(crate) async fn send(
        &self,
        request: Request,
        max_bytes: usize,
        timeout: Duration,
    ) -> Result<Page, DomainError> {
        tokio::time::timeout(timeout, self.follow(request, max_bytes))
            .await
            .map_err(|_| DomainError::unavailable("the page took too long to load"))?
    }

    async fn follow(&self, request: Request, max_bytes: usize) -> Result<Page, DomainError> {
        let raw = self
            .follow_raw(request, max_bytes, |content_type| {
                kind_of(content_type).map(|_| ()).ok_or_else(|| {
                    DomainError::invalid(format!(
                        "{} is not a text page",
                        content_type.unwrap_or("this content")
                    ))
                })
            })
            .await?;
        Ok(Page {
            kind: kind_of(raw.content_type.as_deref()).unwrap_or(Kind::Html),
            url: raw.url,
            status: raw.status,
            body: String::from_utf8_lossy(&raw.body).into_owned(),
            cut: raw.cut,
        })
    }

    /// Follows redirects, checking every hop, then reads at most
    /// `max_bytes` of an answer whose `Content-Type` `accept` lets through.
    pub(crate) async fn follow_raw(
        &self,
        request: Request,
        max_bytes: usize,
        accept: impl Fn(Option<&str>) -> Result<(), DomainError>,
    ) -> Result<Raw, DomainError> {
        let mut url = request.url.clone();
        check_url(&url).map_err(refused)?;
        for _ in 0..=MAX_REDIRECTS {
            let response = self
                .build(&request, &url)?
                .send()
                .await
                .map_err(|e| unreachable_page(&url, &e))?;
            let status = response.status();
            if status.is_redirection() && request.method == Method::GET {
                let location = response
                    .headers()
                    .get(LOCATION)
                    .and_then(|value| value.to_str().ok())
                    .ok_or_else(|| DomainError::unavailable("a redirect without a target"))?;
                url = next_hop(&url, location).map_err(refused)?;
                continue;
            }
            let content_type = response
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            accept(content_type.as_deref())?;
            let (body, cut) = read_capped(response, max_bytes)
                .await
                .map_err(|failure| failure.into_error("the page"))?;
            return Ok(Raw {
                url,
                status: status.as_u16(),
                content_type,
                body,
                cut,
            });
        }
        Err(DomainError::unavailable("too many redirects"))
    }

    /// The request to `url` with the caller's headers and body.
    fn build(&self, request: &Request, url: &Url) -> Result<reqwest::RequestBuilder, DomainError> {
        let mut builder = self
            .client
            .request(request.method.clone(), url.clone())
            .header(
                ACCEPT,
                "text/html,application/xhtml+xml,application/json;q=0.9,text/plain;q=0.9,*/*;q=0.5",
            );
        for (name, value) in &request.headers {
            let name = HeaderName::from_bytes(name.as_bytes())
                .map_err(|_| DomainError::invalid(format!("{name:?} is not a header name")))?;
            let value = HeaderValue::from_str(value)
                .map_err(|_| DomainError::invalid(format!("the {name} header value is invalid")))?;
            builder = builder.header(name, value);
        }
        if let Some(body) = &request.body {
            builder = builder.body(body.clone());
        }
        Ok(builder)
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
#[path = "fetcher_tests.rs"]
mod tests;
