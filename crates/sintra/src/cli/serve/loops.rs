//! The background loops that run beside the gateway, and their shutdown.

use super::ServeOptions;
use anyhow::Context;
use sintra_gateway::{Gateway, GatewayServices};
use sintra_host::ChannelSupervisor;
use sintra_lichess::LichessRunner;
use sintra_scheduler::{SchedulerRunner, WatchRunner};
use std::sync::Arc;

/// The background loops that run beside the gateway, and the browser to
/// quit when it stops.
pub(super) struct Runners {
    pub jobs: SchedulerRunner,
    pub watches: WatchRunner,
    pub lichess: Option<Arc<LichessRunner>>,
    pub browser: Option<Arc<sintra_browser::BrowserService>>,
}

pub(super) async fn serve(
    options: ServeOptions,
    services: GatewayServices,
    supervisor: ChannelSupervisor,
    runners: Runners,
) -> anyhow::Result<()> {
    let listener = tokio::net::TcpListener::bind(options.listen)
        .await
        .with_context(|| format!("cannot listen on {}", options.listen))?;
    tracing::info!(listen = %options.listen, web_dir = ?options.web_dir, "gateway started");
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let (stop_jobs, jobs_stopped) = tokio::sync::oneshot::channel::<()>();
    let jobs = tokio::spawn(runners.jobs.run(async {
        let _ = jobs_stopped.await;
    }));
    let (stop_watches, watches_stopped) = tokio::sync::oneshot::channel::<()>();
    let watches = tokio::spawn(runners.watches.run(async {
        let _ = watches_stopped.await;
    }));
    let (stop_lichess, lichess_stopped) = tokio::sync::oneshot::channel::<()>();
    let lichess = runners.lichess.map(|runner| {
        tokio::spawn(runner.run(async {
            let _ = lichess_stopped.await;
        }))
    });
    let channels = tokio::spawn(async move {
        supervisor
            .run(async {
                let _ = stopped.await;
            })
            .await;
    });
    // The gateway returns on Ctrl-C; the adapters are stopped after it.
    let served = Gateway::new(services, options.web_dir)
        .serve(listener)
        .await;
    let _ = stop_jobs.send(());
    let _ = stop_watches.send(());
    let _ = stop_lichess.send(());
    let _ = stop.send(());
    jobs.await.context("scheduler")?;
    watches.await.context("watches")?;
    if let Some(lichess) = lichess {
        lichess.await.context("lichess")?;
    }
    if let Some(browser) = runners.browser {
        browser.shutdown().await;
    }
    channels.await.context("channel supervisor")?;
    served?;
    Ok(())
}
