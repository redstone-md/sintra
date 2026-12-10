//! The task that checks watches: it sleeps until the next check is due or a
//! watch changes, checks the due ones side by side and starts a turn for
//! each change.

use crate::watch::application::note;
use crate::watch::application::service::Watcher;
use crate::watch::domain::ports::{WatchFilter, WatchRun, WatchTurns};
use crate::watch::domain::value::Observed;
use crate::watch::domain::watch::{Outcome, Watch, WatchState};
use futures_util::future::join_all;
use jiff::{SignedDuration, Timestamp};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

/// Longest sleep between passes; see `SchedulerRunner` for why.
const MAX_SLEEP: Duration = Duration::from_secs(60);
/// How long ended watches stay listed before they are deleted.
const KEEP_ENDED: SignedDuration = SignedDuration::from_hours(24 * 7);

/// Checks the watches of a [`Watcher`] and starts turns through `turns`.
pub struct WatchRunner {
    watcher: Arc<Watcher>,
    turns: Arc<dyn WatchTurns>,
}

impl WatchRunner {
    /// A runner over `watcher`.
    pub fn new(watcher: Arc<Watcher>, turns: Arc<dyn WatchTurns>) -> Self {
        Self { watcher, turns }
    }

    /// Runs until `stop` completes.
    pub async fn run(self, stop: impl Future<Output = ()>) {
        tokio::pin!(stop);
        if !self.watcher.settings.enabled {
            tracing::info!("watches disabled");
            stop.await;
            return;
        }
        match self
            .watcher
            .store
            .prune(Timestamp::now() - KEEP_ENDED)
            .await
        {
            Ok(0) => {}
            Ok(pruned) => tracing::info!(pruned, "deleted old ended watches"),
            Err(error) => tracing::warn!(%error, "cannot prune ended watches"),
        }
        loop {
            let now = Timestamp::now();
            let wait = self.tick(now).await.map_or(MAX_SLEEP, |next| {
                Duration::try_from(next - now)
                    .unwrap_or(Duration::ZERO)
                    .min(MAX_SLEEP)
            });
            tokio::select! {
                () = &mut stop => return,
                () = tokio::time::sleep(wait) => {}
                () = self.watcher.wake.notified() => {}
            }
        }
    }

    /// Ends expired watches, checks the ones due at `now` and returns the
    /// next due time.
    pub async fn tick(&self, now: Timestamp) -> Option<Timestamp> {
        let filter = WatchFilter {
            owner: None,
            active_only: true,
        };
        let watches = match self.watcher.store.list(&filter).await {
            Ok(watches) => watches,
            Err(error) => {
                tracing::warn!(%error, "cannot read the watches");
                return None;
            }
        };
        let mut due = Vec::new();
        let mut waiting = Vec::new();
        for mut watch in watches {
            if watch.expired(now) {
                watch.finish(WatchState::Expired);
                tracing::info!(watch = %watch.id, changes = watch.changes, "watch expired");
                self.save(&watch).await;
            } else if watch.next_check.is_none_or(|at| at <= now) {
                due.push(watch);
            } else {
                waiting.push(watch);
            }
        }
        let checked = join_all(due.into_iter().map(|watch| self.check(watch, now))).await;
        waiting
            .iter()
            .chain(&checked)
            .filter(|watch| watch.is_active())
            .filter_map(|watch| watch.next_check)
            .min()
    }

    /// Reads one watch, saves what it saw before any turn starts and
    /// starts a turn on a change or when the watch stopped.
    async fn check(&self, mut watch: Watch, now: Timestamp) -> Watch {
        let outcome = match self.watcher.source.read(&watch.source).await {
            Ok(value) => watch.observe(Observed::of(&value), now),
            Err(error) => {
                let max = self.watcher.settings.max_failures;
                watch.fail(error.message().to_owned(), now, max)
            }
        };
        self.save(&watch).await;
        let text = match &outcome {
            Outcome::Changed { before } => note::changed(&watch, before.as_ref()),
            Outcome::Stopped => {
                tracing::info!(watch = %watch.id, failures = watch.failures, "watch stopped after failed checks");
                note::stopped(&watch)
            }
            Outcome::Failed => {
                tracing::info!(watch = %watch.id, failures = watch.failures, "watch check failed");
                return watch;
            }
            Outcome::Unchanged => return watch,
        };
        let run = WatchRun {
            watch: watch.id,
            principal: watch.owner.current(&self.watcher.directory, watch.locale),
            audience: watch.audience,
            origin: watch.spot.origin(),
            note: text,
        };
        match self.turns.start(run).await {
            Ok(()) => tracing::info!(watch = %watch.id, "watch started a turn"),
            Err(error) => {
                tracing::warn!(watch = %watch.id, error = %error.message(), "watch turn not started")
            }
        }
        watch
    }

    async fn save(&self, watch: &Watch) {
        if let Err(error) = self.watcher.store.update(watch).await {
            tracing::warn!(watch = %watch.id, %error, "cannot save a watch");
        }
    }
}
