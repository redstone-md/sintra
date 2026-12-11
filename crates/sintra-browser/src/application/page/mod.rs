//! Actions on one tab over the DevTools protocol. Sintra's own scripts run
//! in an isolated world: they share the page's DOM but not its JavaScript,
//! so the page neither sees them nor changes what they read.

mod input;
mod read;

use crate::domain::error::BrowserError;
use crate::domain::snapshot::PageSnapshot;
use chromiumoxide::Page;
use chromiumoxide::cdp::js_protocol::runtime::EvaluateParams;
use serde::de::DeserializeOwned;
use std::time::Duration;

/// The snapshot script.
const SNAPSHOT_JS: &str = include_str!("../js/snapshot.js");
/// How long a navigation may take before the tab is used as it is.
const NAVIGATION_TIMEOUT: Duration = Duration::from_secs(30);
/// How long to wait for the isolated world after a navigation.
const WORLD_WAIT: Duration = Duration::from_secs(2);

/// Maps a protocol error to a browser error.
pub(crate) fn page_error(error: chromiumoxide::error::CdpError) -> BrowserError {
    BrowserError::Page(error.to_string())
}

/// One tab's page.
#[derive(Debug, Clone)]
pub struct TabDriver {
    page: Page,
}

impl TabDriver {
    /// A driver of `page`.
    pub fn new(page: Page) -> Self {
        Self { page }
    }

    /// The page.
    pub fn page(&self) -> &Page {
        &self.page
    }

    /// Opens `url`. A page that keeps loading past the timeout is used as
    /// it is: games often never finish loading.
    pub async fn navigate(&self, url: &str) -> Result<(), BrowserError> {
        match tokio::time::timeout(NAVIGATION_TIMEOUT, self.page.goto(url)).await {
            Ok(Ok(_)) | Err(_) => Ok(()),
            Ok(Err(error)) => Err(page_error(error)),
        }
    }

    /// Reads the page and numbers its interactive elements.
    pub async fn snapshot(&self) -> Result<PageSnapshot, BrowserError> {
        let json: String = self.isolated(SNAPSHOT_JS).await?;
        serde_json::from_str(&json).map_err(|e| BrowserError::Page(e.to_string()))
    }

    /// The page title and address, for tab lists.
    pub async fn title_and_url(&self) -> (String, String) {
        let title = self
            .page
            .get_title()
            .await
            .ok()
            .flatten()
            .unwrap_or_default();
        let url = self.page.url().await.ok().flatten().unwrap_or_default();
        (title, url)
    }

    /// Closes the tab.
    pub async fn close(self) {
        if let Err(error) = self.page.close().await {
            tracing::debug!(%error, "cannot close a tab");
        }
    }

    /// Runs Sintra's `script` in the isolated world and returns its value.
    pub(crate) async fn isolated<T: DeserializeOwned>(
        &self,
        script: &str,
    ) -> Result<T, BrowserError> {
        let context = self.isolated_context().await;
        let mut params = EvaluateParams::new(script);
        params.context_id = context;
        params.return_by_value = Some(true);
        params.await_promise = Some(true);
        let result = self
            .page
            .evaluate_expression(params)
            .await
            .map_err(page_error)?;
        // `null` comes back without a value.
        let value = result.value().cloned().unwrap_or(serde_json::Value::Null);
        serde_json::from_value(value)
            .map_err(|e| BrowserError::Page(format!("unexpected script result: {e}")))
    }

    /// The isolated world's context; the main world when it does not come
    /// up, as on a page that is still loading.
    async fn isolated_context(
        &self,
    ) -> Option<chromiumoxide::cdp::js_protocol::runtime::ExecutionContextId> {
        let deadline = tokio::time::Instant::now() + WORLD_WAIT;
        loop {
            if let Ok(Some(id)) = self.page.secondary_execution_context().await {
                return Some(id);
            }
            if tokio::time::Instant::now() >= deadline {
                return None;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

/// `value` as a JavaScript literal.
pub(crate) fn js_literal<T: serde::Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".into())
}
