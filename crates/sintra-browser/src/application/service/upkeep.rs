//! Upkeep of the running browser: popups join their opener's tabs, and
//! idle tabs and an idle browser are closed.

use super::BrowserService;
use crate::application::page::Page;
use crate::domain::ports::{BrowserSession, Popup};
use std::time::{Duration, Instant};

/// How often idle tabs are looked for.
const REAP_EVERY: Duration = Duration::from_secs(60);

impl BrowserService {
    /// Tabs a page opens itself (popups, `target=_blank`) join its owner's
    /// tabs behind the same guard, or are closed when they may not be open.
    pub(super) async fn adopt_popups(&self, session: &dyn BrowserSession) {
        let mut popups = match session.popups().await {
            Ok(popups) => popups,
            Err(error) => {
                tracing::warn!(%error, "popups will not be adopted");
                return;
            }
        };
        let me = self.me.clone();
        tokio::spawn(async move {
            while let Some(popup) = popups.recv().await {
                let Some(service) = me.upgrade() else { break };
                service.adopt(popup).await;
            }
        });
    }

    async fn adopt(&self, popup: Popup) {
        // Popups of tabs Sintra does not own, as in a browser it attached
        // to, are left alone.
        let Some(parent) = self.lock_tabs().find(|tab| tab.id() == popup.opener) else {
            return;
        };
        let adopted = match self.session.lock().await.as_ref() {
            Some(session) => session.adopt(&popup).await,
            None => return,
        };
        let page = match adopted {
            Ok(driver) => Page::new(driver),
            Err(error) => {
                tracing::debug!(%error, "cannot adopt a popup");
                return;
            }
        };
        let (_, url) = page.title_and_url().await;
        let allowed = match url::Url::parse(&url) {
            Ok(url) => self.policy.check(&url).await.is_ok(),
            Err(_) => false,
        };
        let inserted = allowed.then(|| self.lock_tabs().insert(parent.owner.clone(), page.clone()));
        match inserted {
            Some(Ok(id)) => tracing::info!(tab = %id, opener = %parent.id, "browser popup adopted"),
            _ => page.close().await,
        }
    }

    pub(super) fn spawn_reaper(&self) {
        let me = self.me.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(REAP_EVERY).await;
                let Some(service) = me.upgrade() else { break };
                if !service.reap().await {
                    break;
                }
            }
        });
    }

    /// Closes idle tabs; quits the browser once none is left for the idle
    /// time. Returns whether the browser still runs.
    async fn reap(&self) -> bool {
        let idle = self.settings.idle_close();
        let now = Instant::now();
        let gone = self.lock_tabs().take_idle(idle, now);
        for tab in gone {
            tracing::info!(tab = %tab.id, "idle browser tab closed");
            tab.handle.close().await;
        }
        let quit = {
            let tabs = self.lock_tabs();
            tabs.is_empty() && tabs.untouched_for(now) >= idle
        };
        if quit && let Some(session) = self.session.lock().await.take() {
            session.shutdown().await;
            return false;
        }
        !quit
    }
}
