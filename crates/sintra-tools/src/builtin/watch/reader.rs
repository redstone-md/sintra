//! Reads watch sources through the guarded client of `web.fetch`, with its
//! address guard, size cap and time limit from `[tools.web]`, or from an
//! open tab of the built-in browser.

use super::extract::extract;
use crate::builtin::web::{Fetcher, Kind, Page, Request, squeeze};
use async_trait::async_trait;
use sintra_browser::{BrowserService, TabId};
use sintra_config::ConfigStore;
use sintra_scheduler::{Extract, Source, WatchSource};
use sintra_shared::DomainError;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

/// The [`WatchSource`] over the web: a GET with the watch's headers.
pub struct PageReader {
    fetcher: Fetcher,
    config: Arc<ConfigStore>,
    browser: Option<Arc<BrowserService>>,
}

impl PageReader {
    /// A reader over the live configuration.
    pub fn new(config: Arc<ConfigStore>) -> Result<Self, DomainError> {
        Ok(Self {
            fetcher: Fetcher::new()?,
            config,
            browser: None,
        })
    }

    /// The reader, also reading watches on tabs of `browser`.
    pub fn with_browser(self, browser: Arc<BrowserService>) -> Self {
        Self {
            browser: Some(browser),
            ..self
        }
    }

    /// The tab's visible text, or its HTML for the other extractions. A
    /// watch read keeps the tab from closing as idle.
    async fn read_tab(&self, tab: &str, source: &Source) -> Result<String, DomainError> {
        let browser = self
            .browser
            .as_ref()
            .ok_or_else(|| DomainError::unavailable("the built-in browser is off"))?;
        let tab = TabId::parse(tab);
        if source.extract == Extract::Text {
            return Ok(squeeze(&browser.tab_text(&tab).await?));
        }
        let page = Page {
            url: Url::parse(&source.url)
                .map_err(|_| DomainError::invalid("this is not a valid link"))?,
            status: 200,
            kind: Kind::Html,
            body: browser.tab_html(&tab).await?,
            cut: false,
        };
        extract_aside(page, source.extract.clone()).await
    }
}

/// Extracts on a blocking thread: HTML parsing takes a while on a Pi; keep
/// it off the async workers.
async fn extract_aside(page: Page, how: Extract) -> Result<String, DomainError> {
    tokio::task::spawn_blocking(move || extract(&page, &how))
        .await
        .map_err(|_| DomainError::unavailable("the page could not be read"))?
}

#[async_trait]
impl WatchSource for PageReader {
    async fn read(&self, source: &Source) -> Result<String, DomainError> {
        if let Some(tab) = &source.tab {
            return self.read_tab(tab, source).await;
        }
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
        extract_aside(page, source.extract.clone()).await
    }
}
