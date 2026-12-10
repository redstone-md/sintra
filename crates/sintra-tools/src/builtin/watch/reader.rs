//! Reads watch sources through the guarded client of `web.fetch`, with its
//! address guard, size cap and time limit from `[tools.web]`.

use super::extract::extract;
use crate::builtin::web::{Fetcher, Request};
use async_trait::async_trait;
use sintra_config::ConfigStore;
use sintra_scheduler::{Source, WatchSource};
use sintra_shared::DomainError;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

/// The [`WatchSource`] over the web: a GET with the watch's headers.
pub struct PageReader {
    fetcher: Fetcher,
    config: Arc<ConfigStore>,
}

impl PageReader {
    /// A reader over the live configuration.
    pub fn new(config: Arc<ConfigStore>) -> Result<Self, DomainError> {
        Ok(Self {
            fetcher: Fetcher::new()?,
            config,
        })
    }
}

#[async_trait]
impl WatchSource for PageReader {
    async fn read(&self, source: &Source) -> Result<String, DomainError> {
        let url = Url::parse(&source.url)
            .map_err(|_| DomainError::invalid("this is not a valid link"))?;
        let web = self.config.get().tools.web.clone();
        let request = Request {
            headers: source
                .headers
                .iter()
                .map(|(name, value)| (name.clone(), value.expose().to_owned()))
                .collect(),
            ..Request::get(url)
        };
        let page = self
            .fetcher
            .fetch_request(
                request,
                web.fetch_max_bytes,
                Duration::from_secs(web.timeout_secs),
            )
            .await?;
        let how = source.extract.clone();
        // HTML parsing takes a while on a Pi; keep it off the async workers.
        tokio::task::spawn_blocking(move || extract(&page, &how))
            .await
            .map_err(|_| DomainError::unavailable("the page could not be read"))?
    }
}
