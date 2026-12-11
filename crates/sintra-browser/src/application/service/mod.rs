//! The browser service: starts the browser on first use, keeps the tabs of
//! each conversation apart and closes what nobody uses.

mod upkeep;

use crate::application::page::Page;
use crate::domain::error::BrowserError;
use crate::domain::hosts::HostRules;
use crate::domain::policy::NavigationPolicy;
use crate::domain::ports::{BrowserSession, NavigationGuard};
use crate::domain::registry::{Tab, TabRegistry};
use crate::domain::settings::BrowserSettings;
use crate::domain::tab::{Access, TabId, TabOwner, TabView};
use crate::infrastructure::engine;
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::Instant;
use tokio::sync::{Mutex as AsyncMutex, MutexGuard as AsyncGuard};

/// The running browser behind its lock. A guard mapped to the session
/// itself would make the callers' futures Send for one lifetime only.
type SessionSlot<'a> = AsyncGuard<'a, Option<Box<dyn BrowserSession>>>;

fn not_running() -> BrowserError {
    BrowserError::Launch("the browser is not running".into())
}

/// The built-in browser as the tools, the watches and the dashboard use it.
pub struct BrowserService {
    me: Weak<Self>,
    settings: BrowserSettings,
    pub(crate) policy: NavigationPolicy,
    session: AsyncMutex<Option<Box<dyn BrowserSession>>>,
    tabs: Mutex<TabRegistry<Page>>,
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
            .is_some_and(|session| session.alive())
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
        tab.handle.navigate(url.as_str()).await?;
        self.render(&tab).await
    }

    /// The tabs `access` reaches.
    pub async fn tabs(&self, access: Access<'_>) -> Vec<TabView> {
        let tabs = self.lock_tabs().list(access);
        let now = Instant::now();
        let mut views = Vec::with_capacity(tabs.len());
        for tab in tabs {
            let (title, url) = tab.handle.title_and_url().await;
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
    ) -> Result<Tab<Page>, BrowserError> {
        self.lock_tabs().resolve(access, id)
    }

    /// The tab's snapshot as the model reads it.
    pub(crate) async fn render(&self, tab: &Tab<Page>) -> Result<String, BrowserError> {
        let snapshot = tab.handle.snapshot().await?;
        Ok(snapshot.render(&tab.id, self.settings.config.snapshot_max_chars))
    }

    async fn new_tab(&self, owner: TabOwner) -> Result<Tab<Page>, BrowserError> {
        let slot = self.session().await?;
        self.lock_tabs().check_room()?;
        let session = slot.as_ref().ok_or_else(not_running)?;
        let handle = Page::new(session.new_page().await?);
        drop(slot);
        let inserted = self.lock_tabs().insert(owner, handle.clone());
        match inserted {
            Ok(id) => self.tab(Access::Any, Some(&id)),
            Err(error) => {
                handle.close().await;
                Err(error)
            }
        }
    }

    /// The running browser, started now if needed. A browser that went
    /// away is started again and its tabs are forgotten.
    async fn session(&self) -> Result<SessionSlot<'_>, BrowserError> {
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
            let session = engine::launch(&self.settings, self.policy.clone()).await?;
            self.adopt_popups(session.as_ref()).await;
            self.spawn_reaper();
            *slot = Some(session);
        }
        Ok(slot)
    }

    fn lock_tabs(&self) -> MutexGuard<'_, TabRegistry<Page>> {
        // The registry stays consistent even if a holder panicked.
        self.tabs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
