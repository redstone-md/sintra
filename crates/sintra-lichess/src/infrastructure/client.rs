//! The Lichess HTTP API over reqwest: JSON requests one at a time, NDJSON
//! streams, the token from the environment or `sintra.secrets.toml`, which
//! is never logged.

use super::ndjson::Ndjson;
use super::rate::RateGate;
use crate::domain::error::LichessError;
use reqwest::{Method, RequestBuilder, Response, StatusCode};
use serde::de::DeserializeOwned;
use sintra_config::{LichessConfig, SecretStore};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

/// Time limit of one request.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
/// Time a stream may stay silent: Lichess sends a keep-alive line every
/// few seconds.
const STREAM_SILENCE: Duration = Duration::from_secs(30);
/// Longest error message kept from Lichess.
const MAX_MESSAGE: usize = 200;
/// Lichess asks every client to name itself.
const USER_AGENT: &str = concat!(
    "sintra/",
    env!("CARGO_PKG_VERSION"),
    " (+",
    env!("CARGO_PKG_REPOSITORY"),
    ")"
);

/// The Lichess API of one account.
pub struct LichessClient {
    requests: reqwest::Client,
    streams: reqwest::Client,
    base: String,
    secrets: Arc<SecretStore>,
    gate: RateGate,
    one_at_a_time: Mutex<()>,
}

impl std::fmt::Debug for LichessClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The secrets store holds the token: never print it.
        f.debug_struct("LichessClient")
            .field("base", &self.base)
            .finish_non_exhaustive()
    }
}

impl LichessClient {
    /// A client of `base_url` with the token from `secrets`.
    pub fn new(base_url: &str, secrets: Arc<SecretStore>) -> Result<Self, LichessError> {
        let build = |builder: reqwest::ClientBuilder| {
            builder
                .user_agent(USER_AGENT)
                .connect_timeout(Duration::from_secs(10))
                .build()
                .map_err(|e| LichessError::Network(e.to_string()))
        };
        Ok(Self {
            requests: build(reqwest::Client::builder().timeout(REQUEST_TIMEOUT))?,
            streams: build(reqwest::Client::builder().read_timeout(STREAM_SILENCE))?,
            base: base_url.trim_end_matches('/').to_owned(),
            secrets,
            gate: RateGate::default(),
            one_at_a_time: Mutex::new(()),
        })
    }

    /// Whether a token is set.
    pub fn has_token(&self) -> bool {
        self.secrets.get(LichessConfig::TOKEN).is_some()
    }

    /// `GET path` read as JSON.
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, LichessError> {
        let response = self.send(Method::GET, path, &[]).await?;
        response
            .json()
            .await
            .map_err(|e| LichessError::Network(format!("unreadable answer: {e}")))
    }

    /// `POST path` with form fields; the answer is only checked.
    pub async fn post(&self, path: &str, form: &[(&str, String)]) -> Result<(), LichessError> {
        self.send(Method::POST, path, form).await.map(drop)
    }

    /// Opens the NDJSON stream at `path`. Waits out a rate-limit pause
    /// first, as a stream reconnects on its own.
    pub async fn stream(&self, path: &str) -> Result<Ndjson, LichessError> {
        if let Some(pause) = self.gate.remaining() {
            tokio::time::sleep(pause).await;
        }
        let request = self.authorized(self.streams.get(self.url(path)))?;
        let response = request
            .send()
            .await
            .map_err(|e| LichessError::Network(e.to_string()))?;
        Ok(Ndjson::new(self.check(response).await?))
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        form: &[(&str, String)],
    ) -> Result<Response, LichessError> {
        if let Some(pause) = self.gate.remaining() {
            return Err(LichessError::RateLimited(pause.as_secs().max(1)));
        }
        let _one = self.one_at_a_time.lock().await;
        let mut request = self.requests.request(method.clone(), self.url(path));
        if method == Method::POST {
            request = request.form(form);
        }
        let response = self
            .authorized(request)?
            .send()
            .await
            .map_err(|e| LichessError::Network(e.to_string()))?;
        self.check(response).await
    }

    fn authorized(&self, request: RequestBuilder) -> Result<RequestBuilder, LichessError> {
        let token = self
            .secrets
            .get(LichessConfig::TOKEN)
            .ok_or(LichessError::NoToken)?;
        Ok(request.bearer_auth(token))
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    /// The response when it succeeded, else the error it carries.
    async fn check(&self, response: Response) -> Result<Response, LichessError> {
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        if status == StatusCode::TOO_MANY_REQUESTS {
            let pause = self.gate.limited(response.headers());
            return Err(LichessError::RateLimited(pause.as_secs()));
        }
        let body = response.text().await.unwrap_or_default();
        let message = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_owned))
            .unwrap_or(body);
        let message: String = message.trim().chars().take(MAX_MESSAGE).collect();
        Err(match status {
            StatusCode::UNAUTHORIZED => LichessError::Unauthorized,
            StatusCode::NOT_FOUND => LichessError::NotFound(message),
            _ => LichessError::Api {
                status: status.as_u16(),
                message,
            },
        })
    }
}
