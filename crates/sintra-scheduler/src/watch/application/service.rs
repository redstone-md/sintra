//! Creating, listing and cancelling watches.

use crate::application::requester::Requester;
use crate::domain::job::Owner;
use crate::domain::target::Spot;
use crate::watch::application::settings::WatchSettings;
use crate::watch::domain::error::WatchError;
use crate::watch::domain::ports::{WatchFilter, WatchSource, WatchStore};
use crate::watch::domain::source::Source;
use crate::watch::domain::value::Observed;
use crate::watch::domain::watch::{Watch, WatchId, WatchState};
use jiff::{SignedDuration, Timestamp};
use sintra_identity::Directory;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Notify;

/// Longest label.
const MAX_LABEL_CHARS: usize = 80;
/// Longest instruction.
const MAX_INSTRUCTION_CHARS: usize = 1_000;
/// Longest interval between checks.
const MAX_INTERVAL: Duration = Duration::from_secs(24 * 3600);

/// A watch to create.
#[derive(Debug, Clone)]
pub struct WatchPlan {
    /// A short name for people.
    pub label: String,
    /// What to read.
    pub source: Source,
    /// What to do on a change.
    pub instruction: String,
    /// Time between checks; `None` for the default.
    pub interval: Option<Duration>,
    /// How long it lives; `None` for the default.
    pub lifetime: Option<Duration>,
}

/// The watch use cases, shared by the tools and the dashboard; the
/// [`crate::watch::application::runner::WatchRunner`] checks the watches.
pub struct Watcher {
    pub(crate) store: Arc<dyn WatchStore>,
    pub(crate) source: Arc<dyn WatchSource>,
    pub(crate) directory: Directory,
    pub(crate) settings: WatchSettings,
    pub(crate) wake: Notify,
}

impl Watcher {
    /// Creates the service; `directory` comes from `acl.toml`.
    pub fn new(
        store: Arc<dyn WatchStore>,
        source: Arc<dyn WatchSource>,
        directory: Directory,
        settings: WatchSettings,
    ) -> Self {
        Self {
            store,
            source,
            directory,
            settings,
            wake: Notify::new(),
        }
    }

    /// The settings in force.
    pub fn settings(&self) -> &WatchSettings {
        &self.settings
    }

    /// Reads the source once, so a wrong address or path fails now and the
    /// first value is the baseline, then saves the watch.
    pub async fn create(
        &self,
        requester: &Requester,
        plan: WatchPlan,
    ) -> Result<Watch, WatchError> {
        if !self.settings.enabled {
            return Err(WatchError::Disabled);
        }
        let label = bounded("label", &plan.label, MAX_LABEL_CHARS)?;
        let instruction = bounded("instruction", &plan.instruction, MAX_INSTRUCTION_CHARS)?;
        let me = &requester.principal.id;
        let filter = WatchFilter {
            owner: Some(me.clone()),
            active_only: true,
        };
        let max = self.settings.max_active;
        if self.store.list(&filter).await?.len() >= max {
            return Err(WatchError::TooMany(max));
        }
        let interval = plan
            .interval
            .unwrap_or(self.settings.default_interval)
            .clamp(self.settings.min_interval, MAX_INTERVAL);
        let lifetime = plan
            .lifetime
            .unwrap_or(self.settings.default_ttl)
            .min(self.settings.max_ttl);
        let value = self
            .source
            .read(&plan.source)
            .await
            .map_err(|e| WatchError::Source(e.message().to_owned()))?;
        let now = Timestamp::now();
        let expires_at = now + SignedDuration::try_from(lifetime).unwrap_or(SignedDuration::ZERO);
        let mut watch = Watch {
            id: WatchId(0),
            owner: Owner::from(&requester.principal),
            label,
            source: plan.source,
            instruction,
            spot: Spot::from(requester.origin.as_ref()),
            locale: requester.principal.locale,
            audience: requester.audience,
            interval_seconds: interval.as_secs(),
            created_at: now,
            expires_at,
            next_check: None,
            last_check: None,
            last_change: None,
            value: None,
            changes: 0,
            failures: 0,
            last_error: None,
            state: WatchState::Active,
        };
        watch.observe(Observed::of(&value), now);
        let watch = self.store.insert(watch).await?;
        self.wake.notify_one();
        Ok(watch)
    }

    /// The caller's active watches.
    pub async fn list(&self, requester: &Requester) -> Result<Vec<Watch>, WatchError> {
        let filter = WatchFilter {
            owner: Some(requester.principal.id.clone()),
            active_only: true,
        };
        Ok(self.store.list(&filter).await?)
    }

    /// Every watch, ended ones included, for the dashboard.
    pub async fn list_all(&self) -> Result<Vec<Watch>, WatchError> {
        Ok(self.store.list(&WatchFilter::default()).await?)
    }

    /// Cancels the caller's watch `id`.
    pub async fn cancel(&self, requester: &Requester, id: WatchId) -> Result<Watch, WatchError> {
        let watch = self.store.get(id).await?.ok_or(WatchError::NotFound)?;
        if !watch.belongs_to(&requester.principal.id) {
            return Err(WatchError::NotFound);
        }
        self.finish(watch).await
    }

    /// Cancels any watch, for the dashboard owner.
    pub async fn cancel_any(&self, id: WatchId) -> Result<Watch, WatchError> {
        let watch = self.store.get(id).await?.ok_or(WatchError::NotFound)?;
        self.finish(watch).await
    }

    async fn finish(&self, mut watch: Watch) -> Result<Watch, WatchError> {
        if !watch.is_active() {
            return Err(WatchError::NotFound);
        }
        watch.finish(WatchState::Cancelled);
        self.store.update(&watch).await?;
        self.wake.notify_one();
        Ok(watch)
    }
}

/// `text` trimmed, refused when empty or longer than `max` characters.
fn bounded(name: &str, text: &str, max: usize) -> Result<String, WatchError> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > max {
        return Err(WatchError::Invalid(format!(
            "{name} must have 1 to {max} characters"
        )));
    }
    Ok(text.to_owned())
}
