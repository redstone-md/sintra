//! `sintra-speech serve`.

use crate::application::server::SpeechServer;
use crate::domain::ports::Recorder;
use crate::domain::settings::Settings;
use crate::infrastructure::capture::CaptureDir;
use crate::infrastructure::memory::rss_mib;
use crate::infrastructure::models::store::ModelStore;
use crate::infrastructure::sherpa::load_engines;
use sintra_speech_protocol::Endpoint;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

/// Loads the models and serves until Ctrl-C or SIGTERM.
pub fn run(
    mut settings: Settings,
    config_path: &Path,
    socket: Option<PathBuf>,
    tcp: Option<SocketAddr>,
) -> anyhow::Result<()> {
    if let Some(socket) = socket {
        settings.socket = socket;
    }
    settings.tcp = tcp.or(settings.tcp);
    let started = Instant::now();
    crate::application::stats::install();
    let store = ModelStore::new(settings.models_dir.clone());
    let engines = Arc::new(load_engines(&settings, &store)?);
    let (rss, _) = rss_mib().unwrap_or_default();
    tracing::info!(
        seconds = format!("{:.1}", started.elapsed().as_secs_f32()),
        rss_mib = format!("{rss:.0}"),
        voices = ?engines.tts.loaded(),
        "models loaded"
    );
    super::runtime()?.block_on(async move {
        // The gRPC channel of a final pass needs the runtime to exist.
        let recorder = settings.capture_dir.clone().map(|dir| {
            tracing::warn!(dir = %dir.display(), "recording every voice stream for diagnosis (speech.capture_dir)");
            Arc::new(CaptureDir(dir)) as Arc<dyn Recorder>
        });
        let server = SpeechServer::new(engines, super::cloud::final_pass(config_path)?, recorder);
        let unix = Endpoint::Unix(settings.socket.clone());
        let unix_listener = unix.bind().await?;
        tracing::info!(endpoint = %unix, "listening");
        let tcp_task = match settings.tcp {
            Some(addr) => {
                let endpoint = Endpoint::Tcp(addr);
                let listener = endpoint.bind().await?;
                tracing::info!(%endpoint, "listening");
                Some(tokio::spawn(server.clone().serve(listener)))
            }
            None => None,
        };
        let result = tokio::select! {
            r = server.serve(unix_listener) => r.map_err(anyhow::Error::from),
            r = shutdown() => r,
        };
        if let Some(task) = tcp_task {
            task.abort();
        }
        std::fs::remove_file(&settings.socket).ok();
        result
    })
}

/// Resolves on Ctrl-C or SIGTERM, so systemd stops the service cleanly.
async fn shutdown() -> anyhow::Result<()> {
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    tokio::select! {
        r = tokio::signal::ctrl_c() => r?,
        _ = term.recv() => {}
    }
    tracing::info!("stopping");
    Ok(())
}
