//! The dashboard's Browser page: the open tabs, a live view of one and the
//! owner's clicks and typing in it, for example to pass a human check.

use crate::domain::browser::{BrowserDto, InputRequest};
use crate::domain::error::GatewayError;
use sintra_browser::{Access, BrowserEngine, BrowserError, BrowserService, TabId};
use std::sync::Arc;

/// `/browser` use cases, as the owner who holds the gateway token.
pub struct BrowserAdminService {
    browser: Option<Arc<BrowserService>>,
}

impl BrowserAdminService {
    /// The service; `None` when `[browser] enabled` is off.
    pub fn new(browser: Option<Arc<BrowserService>>) -> Self {
        Self { browser }
    }

    /// Whether it is on, whether it runs, and every tab.
    pub async fn view(&self) -> BrowserDto {
        let Some(browser) = &self.browser else {
            return BrowserDto {
                enabled: false,
                engine: BrowserEngine::default(),
                running: false,
                headless: true,
                max_tabs: 0,
                tabs: Vec::new(),
            };
        };
        let config = &browser.settings().config;
        BrowserDto {
            enabled: true,
            engine: config.engine,
            running: browser.running().await,
            headless: config.headless && config.cdp_url.is_none(),
            max_tabs: config.max_tabs,
            tabs: browser.tabs(Access::Any).await,
        }
    }

    /// Opens `url` in a new dashboard tab.
    pub async fn open(&self, url: &str) -> Result<BrowserDto, GatewayError> {
        self.browser()?.open_for_dashboard(url).await?;
        Ok(self.view().await)
    }

    /// Closes any tab.
    pub async fn close(&self, id: &str) -> Result<(), GatewayError> {
        Ok(self
            .browser()?
            .close(Access::Any, &TabId::parse(id))
            .await?)
    }

    /// A JPEG of the tab's viewport.
    pub async fn screenshot(&self, id: &str) -> Result<Vec<u8>, GatewayError> {
        Ok(self.browser()?.screenshot(&TabId::parse(id)).await?)
    }

    /// Forwards the owner's click, typing, key or scroll.
    pub async fn input(&self, id: &str, request: InputRequest) -> Result<(), GatewayError> {
        let input = request.into_input().map_err(BrowserError::Invalid)?;
        Ok(self
            .browser()?
            .live_input(&TabId::parse(id), &input)
            .await?)
    }

    fn browser(&self) -> Result<&Arc<BrowserService>, GatewayError> {
        self.browser
            .as_ref()
            .ok_or(GatewayError::Browser(BrowserError::Disabled))
    }
}
