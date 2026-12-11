//! Chrome or Chromium over the DevTools protocol through `chromiumoxide`:
//! launched with Sintra's profile, or an existing one attached over its
//! DevTools address.

mod interceptor;
mod launch;
mod page;

use crate::domain::error::BrowserError;
use crate::domain::policy::NavigationPolicy;
use crate::domain::ports::{BrowserSession, PageDriver, Popup};
use crate::domain::settings::BrowserSettings;
use async_trait::async_trait;
use chromiumoxide::Browser;
use chromiumoxide::cdp::browser_protocol::target::{EventTargetCreated, TargetId};
use chromiumoxide::handler::HandlerConfig;
use futures_util::StreamExt;
use page::ChromePage;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

pub use launch::installed;

/// How long a launched browser may take to quit before it is killed.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

fn page_error(error: chromiumoxide::error::CdpError) -> BrowserError {
    BrowserError::Page(error.to_string())
}

/// The browser and the task that pumps its protocol messages.
pub struct ChromeSession {
    browser: Browser,
    pump: JoinHandle<()>,
    launched: bool,
    policy: NavigationPolicy,
}

impl ChromeSession {
    /// Launches Chrome, or attaches when `cdp_url` is set.
    pub async fn start(
        settings: &BrowserSettings,
        policy: NavigationPolicy,
    ) -> Result<Self, BrowserError> {
        let failed = |e: chromiumoxide::error::CdpError| BrowserError::Launch(e.to_string());
        let config = &settings.config;
        let (browser, mut handler, launched) = match &config.cdp_url {
            Some(url) => {
                // The attached browser keeps its own window size and checks
                // certificates as it always does.
                let handler = HandlerConfig {
                    ignore_https_errors: false,
                    viewport: None,
                    ..HandlerConfig::default()
                };
                let (browser, events) = Browser::connect_with_config(url.clone(), handler)
                    .await
                    .map_err(failed)?;
                (browser, events, false)
            }
            None => {
                let (browser, events) = Browser::launch(launch::config(settings)?)
                    .await
                    .map_err(failed)?;
                (browser, events, true)
            }
        };
        let pump = tokio::spawn(async move {
            while let Some(event) = handler.next().await {
                if let Err(error) = event {
                    tracing::debug!(%error, "browser protocol message failed");
                }
            }
        });
        tracing::info!(launched, headless = config.headless, "chrome started");
        Ok(Self {
            browser,
            pump,
            launched,
            policy,
        })
    }

    async fn guarded(
        &self,
        page: chromiumoxide::Page,
    ) -> Result<Arc<dyn PageDriver>, BrowserError> {
        let guard = interceptor::guard(&page, self.policy.clone()).await?;
        Ok(Arc::new(ChromePage::new(page, guard)))
    }
}

#[async_trait]
impl BrowserSession for ChromeSession {
    fn alive(&self) -> bool {
        !self.pump.is_finished()
    }

    async fn new_page(&self) -> Result<Arc<dyn PageDriver>, BrowserError> {
        let page = self
            .browser
            .new_page("about:blank")
            .await
            .map_err(page_error)?;
        self.guarded(page).await
    }

    async fn popups(&self) -> Result<mpsc::UnboundedReceiver<Popup>, BrowserError> {
        let mut created = self
            .browser
            .event_listener::<EventTargetCreated>()
            .await
            .map_err(page_error)?;
        let (sender, receiver) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            while let Some(event) = created.next().await {
                let info = &event.target_info;
                let Some(opener) = &info.opener_id else {
                    continue;
                };
                let popup = Popup {
                    id: info.target_id.as_ref().to_owned(),
                    opener: opener.as_ref().to_owned(),
                };
                if info.r#type == "page" && sender.send(popup).is_err() {
                    break;
                }
            }
        });
        Ok(receiver)
    }

    async fn adopt(&self, popup: &Popup) -> Result<Arc<dyn PageDriver>, BrowserError> {
        // The protocol client attaches to a new target a moment after the
        // browser reports it.
        let target = TargetId::from(popup.id.clone());
        for _ in 0..20 {
            if let Ok(page) = self.browser.get_page(target.clone()).await {
                return self.guarded(page).await;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        Err(BrowserError::Page("the popup did not attach".into()))
    }

    async fn shutdown(mut self: Box<Self>) {
        if self.launched {
            let _ = tokio::time::timeout(CLOSE_TIMEOUT, self.browser.close()).await;
            if tokio::time::timeout(CLOSE_TIMEOUT, self.browser.wait())
                .await
                .is_err()
            {
                let _ = self.browser.kill().await;
            }
        }
        self.pump.abort();
        tracing::info!("chrome stopped");
    }
}
