//! Upkeep of the running browser: popups join their opener's tabs, and
//! idle tabs and an idle browser are closed.

use super::BrowserService;
use crate::infrastructure::session::Session;
use chromiumoxide::Page;
use chromiumoxide::cdp::browser_protocol::target::TargetId;
use std::time::{Duration, Instant};

/// How often idle tabs are looked for.
const REAP_EVERY: Duration = Duration::from_secs(60);

impl BrowserService {
    /// Tabs a page opens itself (popups, `target=_blank`) join its owner's
    /// tabs behind the same guard, or are closed when they may not be open.
    pub(super) async fn adopt_popups(&self, session: &Session) {
        let mut created = match session.new_targets().await {
            Ok(events) => events,
            Err(error) => {
                tracing::warn!(%error, "popups will not be adopted");
                return;
            }
        };
        let me = self.me.clone();
        tokio::spawn(async move {
            use futures_util::StreamExt;
            while let Some(event) = created.next().await {
                let info = &event.target_info;
                let Some(opener) = info.opener_id.clone() else {
                    continue;
                };
                let Some(service) = me.upgrade() else { break };
                if info.r#type == "page" {
                    service.adopt(info.target_id.clone(), opener).await;
                }
            }
        });
    }

    async fn adopt(&self, target: TargetId, opener: TargetId) {
        let Some(parent) = self.lock_tabs().find(|handle| handle.target == opener) else {
            return;
        };
        let Some(page) = self.attached_page(target).await else {
            return;
        };
        let Ok(handle) = self.protect(page).await else {
            return;
        };
        let (_, url) = handle.driver.title_and_url().await;
        let allowed = match url::Url::parse(&url) {
            Ok(url) => self.policy.check(&url).await.is_ok(),
            Err(_) => false,
        };
        let inserted = allowed.then(|| {
            self.lock_tabs()
                .insert(parent.owner.clone(), handle.clone())
        });
        match inserted {
            Some(Ok(id)) => tracing::info!(tab = %id, opener = %parent.id, "browser popup adopted"),
            _ => handle.close().await,
        }
    }

    /// The popup's page once the protocol client has attached to it.
    async fn attached_page(&self, target: TargetId) -> Option<Page> {
        for _ in 0..20 {
            {
                let slot = self.session.lock().await;
                if let Ok(page) = slot.as_ref()?.page(target.clone()).await {
                    return Some(page);
                }
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        None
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
