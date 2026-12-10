//! Wires the watches: kept in `sintra.db`, read through the guarded web
//! client or the built-in browser's tabs, `[watch]` limits, and turns
//! started in the channels' conversations.

use crate::runtime::Runtime;
use sintra_agent::SqliteHistory;
use sintra_config::WatchConfig;
use sintra_host::ChannelHost;
use sintra_scheduler::{WatchRunner, WatchSettings, Watcher};
use sintra_tools::PageReader;
use std::sync::Arc;
use std::time::Duration;

/// The watch service over `history`'s database, as configured at start.
pub fn watcher(runtime: &Runtime, history: &SqliteHistory) -> anyhow::Result<Arc<Watcher>> {
    let settings = settings(&runtime.store.get().watch);
    tracing::info!(enabled = settings.enabled, "watches configured");
    let mut reader = PageReader::new(runtime.store.clone())
        .map_err(|e| anyhow::anyhow!("cannot set up the watch reader: {}", e.message()))?;
    if let Some(browser) = &runtime.browser {
        reader = reader.with_browser(browser.clone());
    }
    Ok(Arc::new(Watcher::new(
        Arc::new(history.watches()),
        Arc::new(reader),
        runtime.acl.directory.clone(),
        settings,
    )))
}

/// The runner, with turns run in the conversations `host` serves.
pub fn runner(watcher: Arc<Watcher>, host: ChannelHost) -> WatchRunner {
    WatchRunner::new(watcher, Arc::new(host))
}

fn settings(config: &WatchConfig) -> WatchSettings {
    let minutes = |m: u64| Duration::from_secs(m * 60);
    WatchSettings {
        enabled: config.enabled,
        min_interval: Duration::from_secs(config.min_interval_seconds),
        default_interval: Duration::from_secs(config.default_interval_seconds),
        max_active: config.max_active,
        default_ttl: minutes(config.default_ttl_minutes),
        max_ttl: minutes(config.max_ttl_minutes),
        max_failures: config.max_failures,
    }
}
