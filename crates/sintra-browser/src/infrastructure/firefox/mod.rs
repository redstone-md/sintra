//! Firefox over WebDriver BiDi, through geckodriver and `thirtyfour`.
//! Firefox has no DevTools protocol any more; BiDi covers what Sintra
//! needs: tabs, navigation, scripts in a sandbox, input actions,
//! screenshots and request interception.

mod interceptor;
mod keys;
mod launch;
mod page;
mod remote_value;

use crate::domain::error::BrowserError;
use crate::domain::policy::NavigationPolicy;
use crate::domain::ports::{BrowserSession, PageDriver, Popup};
use crate::domain::settings::BrowserSettings;
use async_trait::async_trait;
use futures_util::StreamExt;
use page::FirefoxPage;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use thirtyfour::WebDriver;
use thirtyfour::bidi::BiDi;
use thirtyfour::bidi::events::ContextCreated;
use tokio::process::Child;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

/// How long Firefox may take to quit before geckodriver is killed.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

fn bidi_error(error: thirtyfour::bidi::BidiError) -> BrowserError {
    BrowserError::Page(error.to_string())
}

/// Whether Firefox (`executable` or one on `PATH`) and geckodriver are
/// found on this machine.
pub fn installed(executable: Option<&std::path::PathBuf>) -> bool {
    launch::installed(executable)
}

/// A Firefox launched through geckodriver, with every tab guarded.
pub struct FirefoxSession {
    driver: WebDriver,
    bidi: BiDi,
    geckodriver: Mutex<Child>,
    guard: JoinHandle<()>,
}

impl FirefoxSession {
    /// Launches Firefox with Sintra's profile.
    pub async fn start(
        settings: &BrowserSettings,
        policy: NavigationPolicy,
    ) -> Result<Self, BrowserError> {
        let (driver, mut geckodriver) = launch::start(settings).await?;
        let connected = match driver.bidi().await {
            Ok(bidi) => interceptor::guard(&bidi, policy)
                .await
                .map(|guard| (bidi, guard)),
            Err(error) => Err(BrowserError::Launch(error.to_string())),
        };
        let (bidi, guard) = match connected {
            Ok(connected) => connected,
            Err(error) => {
                let _ = driver.quit().await;
                let _ = geckodriver.kill().await;
                return Err(error);
            }
        };
        tracing::info!(headless = settings.config.headless, "firefox started");
        Ok(Self {
            driver,
            bidi,
            geckodriver: Mutex::new(geckodriver),
            guard,
        })
    }

    async fn page(&self, context: String) -> Result<Arc<dyn PageDriver>, BrowserError> {
        let page = FirefoxPage::open(self.bidi.clone(), context).await?;
        Ok(Arc::new(page))
    }
}

#[async_trait]
impl BrowserSession for FirefoxSession {
    fn alive(&self) -> bool {
        let running = self
            .geckodriver
            .lock()
            .map(|mut child| matches!(child.try_wait(), Ok(None)))
            .unwrap_or(false);
        running && !self.guard.is_finished()
    }

    async fn new_page(&self) -> Result<Arc<dyn PageDriver>, BrowserError> {
        // A window per tab: Firefox renders and takes input only in a
        // window's selected tab, and the live view shows any of them.
        let created = self
            .bidi
            .send_raw("browsingContext.create", json!({ "type": "window" }))
            .await
            .map_err(bidi_error)?;
        let context = created
            .get("context")
            .and_then(Value::as_str)
            .ok_or_else(|| BrowserError::Page("no tab was created".into()))?;
        self.page(context.to_owned()).await
    }

    async fn popups(&self) -> Result<mpsc::UnboundedReceiver<Popup>, BrowserError> {
        let mut created = self
            .bidi
            .subscribe::<ContextCreated>()
            .await
            .map_err(bidi_error)?;
        let (sender, receiver) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            while let Some(ContextCreated(info)) = created.next().await {
                let Some(opener) = info.original_opener.filter(|_| info.parent.is_none()) else {
                    continue;
                };
                let popup = Popup {
                    id: info.context.as_str().to_owned(),
                    opener: opener.as_str().to_owned(),
                };
                if sender.send(popup).is_err() {
                    break;
                }
            }
        });
        Ok(receiver)
    }

    async fn adopt(&self, popup: &Popup) -> Result<Arc<dyn PageDriver>, BrowserError> {
        // The guard already covers every tab.
        self.page(popup.id.clone()).await
    }

    async fn shutdown(self: Box<Self>) {
        let Self {
            driver,
            geckodriver,
            guard,
            ..
        } = *self;
        if tokio::time::timeout(CLOSE_TIMEOUT, driver.quit())
            .await
            .is_err()
        {
            tracing::debug!("firefox did not quit in time");
        }
        let mut geckodriver = geckodriver
            .into_inner()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let _ = geckodriver.kill().await;
        guard.abort();
        tracing::info!("firefox stopped");
    }
}
