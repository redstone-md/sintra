//! The open tabs, who owns each and when it was last used.

use crate::domain::error::BrowserError;
use crate::domain::tab::{Access, TabId, TabOwner};
use std::time::{Duration, Instant};

/// One open tab over a page handle `P`.
#[derive(Debug, Clone)]
pub struct Tab<P> {
    /// Its id.
    pub id: TabId,
    /// Whose it is.
    pub owner: TabOwner,
    /// The page behind it.
    pub handle: P,
    /// The last action on it.
    pub last_used: Instant,
}

/// Tabs by id with a cap on how many are open. Generic over the page
/// handle, so the ownership rules are tested without a browser.
#[derive(Debug)]
pub struct TabRegistry<P> {
    tabs: Vec<Tab<P>>,
    opened: u64,
    max: usize,
    touched: Instant,
}

impl<P: Clone> TabRegistry<P> {
    /// An empty registry holding at most `max` tabs.
    pub fn new(max: usize) -> Self {
        Self {
            tabs: Vec::new(),
            opened: 0,
            max,
            touched: Instant::now(),
        }
    }

    /// Fails when no further tab fits.
    pub fn check_room(&self) -> Result<(), BrowserError> {
        if self.tabs.len() >= self.max {
            return Err(BrowserError::TooManyTabs(self.max));
        }
        Ok(())
    }

    /// Adds a tab of `owner` and returns its new id.
    pub fn insert(&mut self, owner: TabOwner, handle: P) -> Result<TabId, BrowserError> {
        self.check_room()?;
        self.opened += 1;
        self.touched = Instant::now();
        let id = TabId::numbered(self.opened);
        self.tabs.push(Tab {
            id: id.clone(),
            owner,
            handle,
            last_used: Instant::now(),
        });
        Ok(id)
    }

    /// The tab `id`, or the caller's most recently used tab when `id` is
    /// `None`, marked as used now.
    pub fn resolve(
        &mut self,
        access: Access<'_>,
        id: Option<&TabId>,
    ) -> Result<Tab<P>, BrowserError> {
        let reachable = self
            .tabs
            .iter_mut()
            .filter(|tab| access.reaches(&tab.owner));
        let tab = match id {
            Some(id) => reachable
                .into_iter()
                .find(|tab| &tab.id == id)
                .ok_or_else(|| BrowserError::UnknownTab(id.to_string()))?,
            None => reachable
                .max_by_key(|tab| tab.last_used)
                .ok_or(BrowserError::NoTab)?,
        };
        let now = Instant::now();
        tab.last_used = now;
        let found = tab.clone();
        self.touched = now;
        Ok(found)
    }

    /// Removes the tab `id` and returns it.
    pub fn remove(&mut self, access: Access<'_>, id: &TabId) -> Result<Tab<P>, BrowserError> {
        let index = self
            .tabs
            .iter()
            .position(|tab| &tab.id == id && access.reaches(&tab.owner))
            .ok_or_else(|| BrowserError::UnknownTab(id.to_string()))?;
        self.touched = Instant::now();
        Ok(self.tabs.remove(index))
    }

    /// The reachable tabs, oldest first.
    pub fn list(&self, access: Access<'_>) -> Vec<Tab<P>> {
        let reachable = self.tabs.iter().filter(|tab| access.reaches(&tab.owner));
        reachable.cloned().collect()
    }

    /// Removes and returns the tabs unused for `idle` or longer.
    pub fn take_idle(&mut self, idle: Duration, now: Instant) -> Vec<Tab<P>> {
        let (gone, kept) = std::mem::take(&mut self.tabs)
            .into_iter()
            .partition(|tab| now.saturating_duration_since(tab.last_used) >= idle);
        self.tabs = kept;
        gone
    }

    /// Removes every tab, when the browser went away.
    pub fn clear(&mut self) -> Vec<Tab<P>> {
        std::mem::take(&mut self.tabs)
    }

    /// Time since a tab was last opened, used or closed.
    pub fn untouched_for(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.touched)
    }

    /// The tab whose page handle satisfies `matches`, for popups opened
    /// by a known tab.
    pub fn find(&self, matches: impl Fn(&P) -> bool) -> Option<Tab<P>> {
        self.tabs.iter().find(|tab| matches(&tab.handle)).cloned()
    }

    /// Whether no tab is open.
    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::TabRegistry;
    use crate::domain::error::BrowserError;
    use crate::domain::tab::{Access, TabId, TabOwner};

    #[test]
    fn a_conversation_reaches_only_its_own_tabs() {
        let (kitchen, office) = (TabOwner::new("discord:1"), TabOwner::new("discord:2"));
        let mut tabs = TabRegistry::new(2);
        let first = tabs.insert(kitchen.clone(), "board").unwrap();
        let second = tabs.insert(office.clone(), "mail").unwrap();
        assert_eq!(
            tabs.insert(kitchen.clone(), "x"),
            Err(BrowserError::TooManyTabs(2))
        );
        let mine = Access::Owner(&kitchen);
        assert_eq!(tabs.resolve(mine, None).unwrap().handle, "board");
        assert_eq!(
            tabs.resolve(mine, Some(&second)).unwrap_err(),
            BrowserError::UnknownTab("t2".into())
        );
        assert!(tabs.remove(mine, &second).is_err());
        assert_eq!(
            tabs.resolve(Access::Any, Some(&second)).unwrap().handle,
            "mail"
        );
        tabs.remove(mine, &first).unwrap();
        assert_eq!(tabs.resolve(mine, None).unwrap_err(), BrowserError::NoTab);
        assert_eq!(
            tabs.resolve(mine, Some(&TabId::parse(" T1 "))).unwrap_err(),
            BrowserError::UnknownTab("t1".into())
        );
    }
}
