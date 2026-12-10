//! The HTTP client of the everyday tools for third-party APIs (weather,
//! search, exchange rates). `web.fetch` uses its own guarded client.

use serde::de::DeserializeOwned;
use sintra_shared::DomainError;
use std::time::Duration;

/// Largest API response read, in bytes.
const MAX_API_BODY: usize = 2 * 1024 * 1024;
/// Time limit of an API call unless the caller gives one.
pub(crate) const API_TIMEOUT: Duration = Duration::from_secs(15);

/// Why an HTTP call failed. Messages name the service and status only, never
/// the request: headers may carry keys.
#[derive(Debug)]
pub(crate) enum HttpFailure {
    /// The server answered with this non-success status.
    Status(u16),
    /// No answer: DNS, connection, TLS or timeout.
    Network,
    /// The body was too large or not what the service documents.
    Body(String),
}

impl HttpFailure {
    /// Whether another key may succeed where this one failed.
    pub(crate) fn is_key_problem(&self) -> bool {
        matches!(self, Self::Status(401 | 402 | 403 | 429 | 432 | 433))
    }

    /// The failure as a tool error that names `service`.
    pub(crate) fn into_error(self, service: &str) -> DomainError {
        DomainError::unavailable(match self {
            Self::Status(code) => format!("{service} answered with HTTP status {code}"),
            Self::Network => format!("{service} did not answer"),
            Self::Body(reason) => format!("{service} sent an unexpected answer: {reason}"),
        })
    }
}

/// A shared client for JSON and HTML APIs. Cheap to clone.
#[derive(Clone)]
pub(crate) struct Http {
    client: reqwest::Client,
}

impl Http {
    /// Builds the client with Sintra's user agent and no contact details.
    pub(crate) fn new() -> Result<Self, DomainError> {
        let client = reqwest::Client::builder()
            .user_agent(concat!("Sintra/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(10))
            .timeout(API_TIMEOUT)
            .build()
            .map_err(|_| DomainError::unavailable("cannot build the HTTP client"))?;
        Ok(Self { client })
    }

    /// The underlying client, for requests with headers or bodies.
    pub(crate) fn client(&self) -> &reqwest::Client {
        &self.client
    }

    /// GETs `url` and parses the JSON answer.
    pub(crate) async fn get_json<T: DeserializeOwned>(
        &self,
        url: url::Url,
    ) -> Result<T, HttpFailure> {
        self.json(self.client.get(url)).await
    }

    /// Sends `request` and parses the JSON answer.
    pub(crate) async fn json<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, HttpFailure> {
        let body = self.bytes(request).await?;
        serde_json::from_slice(&body).map_err(|e| HttpFailure::Body(e.to_string()))
    }

    /// Sends `request` and reads the body as text.
    pub(crate) async fn text(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<String, HttpFailure> {
        let body = self.bytes(request).await?;
        Ok(String::from_utf8_lossy(&body).into_owned())
    }

    async fn bytes(&self, request: reqwest::RequestBuilder) -> Result<Vec<u8>, HttpFailure> {
        let response = request.send().await.map_err(|_| HttpFailure::Network)?;
        // 202 is how DuckDuckGo answers with a bot challenge; no service
        // called here uses it otherwise.
        if !response.status().is_success() || response.status().as_u16() == 202 {
            return Err(HttpFailure::Status(response.status().as_u16()));
        }
        let (body, cut) = read_capped(response, MAX_API_BODY).await?;
        if cut {
            return Err(HttpFailure::Body("the answer is too large".into()));
        }
        Ok(body)
    }
}

/// Reads at most `max` bytes of the body; the flag tells whether more was
/// left unread.
pub(crate) async fn read_capped(
    mut response: reqwest::Response,
    max: usize,
) -> Result<(Vec<u8>, bool), HttpFailure> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| HttpFailure::Network)? {
        let room = max - body.len();
        if chunk.len() > room {
            body.extend_from_slice(&chunk[..room]);
            return Ok((body, true));
        }
        body.extend_from_slice(&chunk);
    }
    Ok((body, false))
}
