//! The browser service: starts the browser on first use, keeps the tabs of
//! each conversation apart and closes what nobody uses.

mod upkeep;

use crate::domain::error::BrowserError;
use crate::domain::hosts::HostRules;
use crate::domain::policy::NavigationPolicy;
use crate::domain::ports::NavigationGuard;
use crate::domain::registry::{Tab, TabRegistry};
use crate::domain::settings::BrowserSettings;
use crate::domain::tab::{Access, TabId, TabOwner, TabView};
use crate::infrastructure::driver::TabDriver;
use crate::infrastructure::interceptor;
use crate::infrastructure::session::Session;
use chromiumoxide::Page;
use chromiumoxide::cdp::browser_protocol::target::TargetId;
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::Instant;
use tokio::sync::{MappedMutexGuard, Mutex as AsyncMutex, MutexGuard as AsyncGuard};
use tokio::task::AbortHandle;

/// A tab's page, its navigation guard and its target id.
#[derive(Debug, Clone)]
pub(crate) struct TabHandle {
    pub(crate) driver: TabDriver,
    guard: AbortHandle,
    target: TargetId,
}

impl TabHandle {
    async fn close(self) {
        self.guard.abort();
        self.driver.close().await;
    }
}

/// The built-in browser as the tools, the watches and the dashboard use it.
pub struct BrowserService {
    me: Weak<Self>,
    settings: BrowserSettings,
    pub(crate) policy: NavigationPolicy,
    session: AsyncMutex<Option<Session>>,
    tabs: Mutex<TabRegistry<TabHandle>>,
}

impl BrowserService {
    /// A service over `settings`; nothing starts until the first tab is
    /// opened. `guard` checks addresses the host rules leave open.
    pub fn new(settings: BrowserSettings, guard: Arc<dyn NavigationGuard>) -> Arc<Self> {
        let config = &settings.config;
        let rules = HostRules::new(&config.allowed_hosts, &config.blocked_hosts);
        let max_tabs = config.max_tabs;
        Arc::new_cyclic(|me| Self {
            me: me.clone(),
            policy: NavigationPolicy::new(rules, guard),
            settings,
            session: AsyncMutex::new(None),
            tabs: Mutex::new(TabRegistry::new(max_tabs)),
        })
    }

    /// The settings it was made with.
    pub fn settings(&self) -> &BrowserSettings {
        &self.settings
    }

    /// Whether a browser is running now.
    pub async fn running(&self) -> bool {
        self.session
            .lock()
            .await
            .as_ref()
            .is_some_and(Session::alive)
    }

    /// Opens `url` in the owner's current tab, or in a new tab when it has
    /// none or `new_tab` is set, and returns the page snapshot.
    pub async fn open(
        &self,
        owner: &TabOwner,
        url: &str,
        new_tab: bool,
    ) -> Result<String, BrowserError> {
        let url = self.policy.parse(url).await?;
        let current = (!new_tab)
            .then(|| self.lock_tabs().resolve(Access::Owner(owner), None).ok())
            .flatten();
        let tab = match current {
            Some(tab) => tab,
            None => self.new_tab(owner.clone()).await?,
        };
        tracing::info!(tab = %tab.id, owner = %owner, "browser opens a page");
        tab.handle.driver.navigate(url.as_str()).await?;
        self.render(&tab).await
    }

    /// The tabs `access` reaches.
    pub async fn tabs(&self, access: Access<'_>) -> Vec<TabView> {
        let tabs = self.lock_tabs().list(access);
        let now = Instant::now();
        let mut views = Vec::with_capacity(tabs.len());
        for tab in tabs {
            let (title, url) = tab.handle.driver.title_and_url().await;
            views.push(TabView {
                idle_seconds: now.saturating_duration_since(tab.last_used).as_secs(),
                id: tab.id,
                owner: tab.owner,
                title,
                url,
            });
        }
        views
    }

    /// Closes the tab `id`.
    pub async fn close(&self, access: Access<'_>, id: &TabId) -> Result<(), BrowserError> {
        let tab = self.lock_tabs().remove(access, id)?;
        tracing::info!(tab = %tab.id, "browser tab closed");
        tab.handle.close().await;
        Ok(())
    }

    /// Closes every tab and quits a launched browser, at shutdown.
    pub async fn shutdown(&self) {
        let tabs = self.lock_tabs().clear();
        for tab in tabs {
            tab.handle.close().await;
        }
        if let Some(session) = self.session.lock().await.take() {
            session.shutdown().await;
        }
    }

    /// The tab `id`, or the caller's latest, marked as used.
    pub(crate) fn tab(
        &self,
        access: Access<'_>,
        id: Option<&TabId>,
    ) -> Result<Tab<TabHandle>, BrowserError> {
        self.lock_tabs().resolve(access, id)
    }

    /// The tab's snapshot as the model reads it.
    pub(crate) async fn render(&self, tab: &Tab<TabHandle>) -> Result<String, BrowserError> {
        let snapshot = tab.handle.driver.snapshot().await?;
        Ok(snapshot.render(&tab.id, self.settings.config.snapshot_max_chars))
    }

    async fn new_tab(&self, owner: TabOwner) -> Result<Tab<TabHandle>, BrowserError> {
        let session = self.session().await?;
        self.lock_tabs().check_room()?;
        let handle = self.protect(session.new_page().await?).await?;
        drop(session);
        let inserted = self.lock_tabs().insert(owner, handle.clone());
        match inserted {
            Ok(id) => self.tab(Access::Any, Some(&id)),
            Err(error) => {
                handle.close().await;
                Err(error)
            }
        }
    }

    async fn protect(&self, page: Page) -> Result<TabHandle, BrowserError> {
        let guard = interceptor::guard(&page, self.policy.clone()).await?;
        Ok(TabHandle {
            target: page.target_id().clone(),
            driver: TabDriver::new(page),
            guard,
        })
    }

    /// The running browser, started now if needed. A browser that went
    /// away is started again and its tabs are forgotten.
    async fn session(&self) -> Result<MappedMutexGuard<'_, Session>, BrowserError> {
        if !self.settings.config.enabled {
            return Err(BrowserError::Disabled);
        }
        let mut slot = self.session.lock().await;
        if slot.as_ref().is_some_and(|session| !session.alive()) {
            tracing::warn!("the browser went away; starting it again");
            self.lock_tabs().clear();
            if let Some(dead) = slot.take() {
                dead.shutdown().await;
            }
        }
        if slot.is_none() {
            let session = Session::start(&self.settings).await?;
            self.adopt_popups(&session).await;
            self.spawn_reaper();
            *slot = Some(session);
        }
        AsyncGuard::try_map(slot, Option::as_mut)
            .map_err(|_| BrowserError::Launch("the browser is not running".into()))
    }

    fn lock_tabs(&self) -> MutexGuard<'_, TabRegistry<TabHandle>> {
        // The registry stays consistent even if a holder panicked.
        self.tabs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
