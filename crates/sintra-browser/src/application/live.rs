//! The dashboard's live view and the watches' reads: they reach every tab,
//! as the owner who holds the gateway token, or a watch whose tab was
//! checked when it was made.

use crate::application::service::BrowserService;
use crate::domain::error::BrowserError;
use crate::domain::tab::{Access, TabId, TabOwner};
use crate::domain::target::LiveInput;

impl BrowserService {
    /// The tab's viewport as a JPEG.
    pub async fn screenshot(&self, id: &TabId) -> Result<Vec<u8>, BrowserError> {
        let tab = self.tab(Access::Any, Some(id))?;
        tab.handle.driver.screenshot().await
    }

    /// Clicks, types, presses or scrolls in a tab for the owner.
    pub async fn live_input(&self, id: &TabId, input: &LiveInput) -> Result<(), BrowserError> {
        let tab = self.tab(Access::Any, Some(id))?;
        tab.handle.driver.live(input).await
    }

    /// Opens `url` in a new dashboard tab and returns its id.
    pub async fn open_for_dashboard(&self, url: &str) -> Result<TabId, BrowserError> {
        let owner = TabOwner::dashboard();
        self.open(&owner, url, true).await?;
        let (id, _) = self.tab_url(&owner, None).await?;
        Ok(id)
    }

    /// The HTML of a tab, for a watch's selector or pattern.
    pub async fn tab_html(&self, id: &TabId) -> Result<String, BrowserError> {
        let tab = self.tab(Access::Any, Some(id))?;
        tab.handle.driver.html().await
    }

    /// The visible text of a tab, for a watch on the whole page.
    pub async fn tab_text(&self, id: &TabId) -> Result<String, BrowserError> {
        let tab = self.tab(Access::Any, Some(id))?;
        tab.handle.driver.visible_text().await
    }
}
