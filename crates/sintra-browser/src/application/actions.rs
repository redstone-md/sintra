//! What the model does in its tabs. Every action answers with a fresh
//! snapshot, so the model sees the result without another call; an
//! inspection answers with element boxes instead.

use crate::application::service::BrowserService;
use crate::domain::error::BrowserError;
use crate::domain::pointer::Drag;
use crate::domain::tab::{Access, TabId, TabOwner};
use crate::domain::target::{Element, Target, WaitFor};
use std::time::Duration;

impl BrowserService {
    /// The snapshot of the owner's tab.
    pub async fn snapshot(
        &self,
        owner: &TabOwner,
        tab: Option<&TabId>,
    ) -> Result<String, BrowserError> {
        let tab = self.tab(Access::Owner(owner), tab)?;
        self.render(&tab).await
    }

    /// Clicks and returns the new snapshot.
    pub async fn click(
        &self,
        owner: &TabOwner,
        tab: Option<&TabId>,
        target: &Target,
    ) -> Result<String, BrowserError> {
        let tab = self.tab(Access::Owner(owner), tab)?;
        tab.handle.click(target).await?;
        self.render(&tab).await
    }

    /// Drags and returns the new snapshot.
    pub async fn drag(
        &self,
        owner: &TabOwner,
        tab: Option<&TabId>,
        drag: &Drag,
    ) -> Result<String, BrowserError> {
        let tab = self.tab(Access::Owner(owner), tab)?;
        tab.handle.drag(drag).await?;
        self.render(&tab).await
    }

    /// The boxes of the elements `selector` matches and of their visible
    /// descendants, cut to the snapshot budget.
    pub async fn inspect(
        &self,
        owner: &TabOwner,
        tab: Option<&TabId>,
        selector: &str,
    ) -> Result<String, BrowserError> {
        let tab = self.tab(Access::Owner(owner), tab)?;
        let inspection = tab.handle.inspect(selector).await?;
        Ok(inspection.render(&tab.id, self.settings().config.snapshot_max_chars))
    }

    /// Types into an element or the focused field and returns the new
    /// snapshot.
    pub async fn type_text(
        &self,
        owner: &TabOwner,
        tab: Option<&TabId>,
        element: Option<&Element>,
        text: &str,
        submit: bool,
    ) -> Result<String, BrowserError> {
        let tab = self.tab(Access::Owner(owner), tab)?;
        tab.handle.type_text(element, text, submit).await?;
        self.render(&tab).await
    }

    /// Presses a key and returns the new snapshot.
    pub async fn press(
        &self,
        owner: &TabOwner,
        tab: Option<&TabId>,
        key: &str,
    ) -> Result<String, BrowserError> {
        let tab = self.tab(Access::Owner(owner), tab)?;
        tab.handle.press(key).await?;
        self.render(&tab).await
    }

    /// Scrolls an element into view or the page by `dy` pixels and returns
    /// the new snapshot.
    pub async fn scroll(
        &self,
        owner: &TabOwner,
        tab: Option<&TabId>,
        element: Option<&Element>,
        dy: f64,
    ) -> Result<String, BrowserError> {
        let tab = self.tab(Access::Owner(owner), tab)?;
        tab.handle.scroll(element, dy).await?;
        self.render(&tab).await
    }

    /// Waits and returns the new snapshot.
    pub async fn wait(
        &self,
        owner: &TabOwner,
        tab: Option<&TabId>,
        what: &WaitFor,
        timeout: Duration,
    ) -> Result<String, BrowserError> {
        let tab = self.tab(Access::Owner(owner), tab)?;
        tab.handle.wait(what, timeout).await?;
        self.render(&tab).await
    }

    /// Runs the model's JavaScript in the page, when `allow_eval` is on.
    pub async fn eval(
        &self,
        owner: &TabOwner,
        tab: Option<&TabId>,
        expression: &str,
    ) -> Result<String, BrowserError> {
        if !self.settings().config.allow_eval {
            return Err(BrowserError::EvalDisabled);
        }
        let tab = self.tab(Access::Owner(owner), tab)?;
        tab.handle.eval(expression).await
    }

    /// The address of the owner's tab, checking it is theirs; a watch on
    /// the tab is made with it.
    pub async fn tab_url(
        &self,
        owner: &TabOwner,
        tab: Option<&TabId>,
    ) -> Result<(TabId, String), BrowserError> {
        let tab = self.tab(Access::Owner(owner), tab)?;
        let (_, url) = tab.handle.title_and_url().await;
        Ok((tab.id, url))
    }
}
