//! Actions on one tab, the same on every engine: Sintra's scripts and the
//! input built from them run over a [`PageDriver`]. The scripts run in the
//! isolated world: they share the page's DOM but not its JavaScript, so the
//! page neither sees them nor changes what they read.

mod input;
mod inspect;
mod read;

use crate::domain::error::BrowserError;
use crate::domain::ports::{PageDriver, World};
use crate::domain::snapshot::PageSnapshot;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use std::time::Duration;

/// The snapshot script.
const SNAPSHOT_JS: &str = include_str!("js/snapshot.js");
/// How long a navigation may take before the tab is used as it is.
const NAVIGATION_TIMEOUT: Duration = Duration::from_secs(30);

/// One tab's page.
#[derive(Debug, Clone)]
pub struct Page {
    driver: Arc<dyn PageDriver>,
}

impl Page {
    /// A page over an engine's tab.
    pub fn new(driver: Arc<dyn PageDriver>) -> Self {
        Self { driver }
    }

    /// The engine's id of the tab.
    pub fn id(&self) -> &str {
        self.driver.id()
    }

    /// Opens `url`. A page that keeps loading past the timeout is used as
    /// it is: games often never finish loading.
    pub async fn navigate(&self, url: &str) -> Result<(), BrowserError> {
        match tokio::time::timeout(NAVIGATION_TIMEOUT, self.driver.navigate(url)).await {
            Ok(Ok(())) | Err(_) => Ok(()),
            Ok(Err(error)) => Err(error),
        }
    }

    /// Reads the page and numbers its interactive elements.
    pub async fn snapshot(&self) -> Result<PageSnapshot, BrowserError> {
        let json: String = self.isolated(SNAPSHOT_JS).await?;
        serde_json::from_str(&json).map_err(|e| BrowserError::Page(e.to_string()))
    }

    /// The page title and address, for tab lists.
    pub async fn title_and_url(&self) -> (String, String) {
        self.driver.title_and_url().await
    }

    /// Closes the tab.
    pub async fn close(&self) {
        self.driver.close().await;
    }

    /// Runs Sintra's `script` in the isolated world and returns its value.
    pub(crate) async fn isolated<T: DeserializeOwned>(
        &self,
        script: &str,
    ) -> Result<T, BrowserError> {
        let value = self.driver.evaluate(script, World::Isolated).await?;
        serde_json::from_value(value)
            .map_err(|e| BrowserError::Page(format!("unexpected script result: {e}")))
    }
}

/// `value` as a JavaScript literal.
pub(crate) fn js_literal<T: serde::Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".into())
}
