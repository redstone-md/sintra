//! Wires the scheduler: jobs in `sintra.db`, delivery through the running
//! channels, `[scheduler]` settings and the zones of `acl.toml`.

use crate::runtime::Runtime;
use sintra_agent::SqliteHistory;
use sintra_config::SchedulerConfig;
use sintra_host::{AgentTasks, ChannelDelivery, ChannelRegistry, CommandService};
use sintra_identity::ToolGate;
use sintra_scheduler::{Scheduler, SchedulerRunner, SchedulerSettings, Zone};
use std::sync::Arc;
use std::time::Duration;

/// The scheduler over `history`'s database, as configured at start.
pub fn scheduler(
    runtime: &Runtime,
    history: &SqliteHistory,
    channels: Arc<ChannelRegistry>,
) -> Arc<Scheduler> {
    let settings = settings(&runtime.store.get().scheduler);
    tracing::info!(enabled = settings.enabled, zone = %settings.zone, "scheduler configured");
    Arc::new(Scheduler::new(
        Arc::new(history.jobs()),
        Arc::new(ChannelDelivery::new(channels)),
        ToolGate::new(runtime.acl.policy.clone()),
        runtime.acl.directory.clone(),
        settings,
    ))
}

/// The runner, with agent tasks run by `commands`' agent.
pub fn runner(scheduler: Arc<Scheduler>, commands: Arc<CommandService>) -> SchedulerRunner {
    SchedulerRunner::new(scheduler, Some(Arc::new(AgentTasks::new(commands))))
}

fn settings(config: &SchedulerConfig) -> SchedulerSettings {
    let zone = config
        .timezone
        .as_deref()
        .and_then(|name| Zone::parse(name).ok())
        .unwrap_or_else(Zone::system);
    SchedulerSettings {
        enabled: config.enabled,
        grace: Duration::from_secs(config.grace_seconds),
        max_jobs_per_person: config.max_jobs_per_person,
        zone,
    }
}
