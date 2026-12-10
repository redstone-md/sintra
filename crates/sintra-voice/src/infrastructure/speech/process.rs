//! Starts `sintra-speech` next to the core and restarts it when it exits, so
//! a Pi needs one service, not two.

use std::path::PathBuf;
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::net::UnixStream;
use tokio::process::Command;
use tokio::task::JoinHandle;

/// First wait before a restart; doubles up to [`MAX_BACKOFF`].
const MIN_BACKOFF: Duration = Duration::from_secs(1);
/// Longest wait between restarts: missing models fail at once, and retrying
/// them every second would only fill the log.
const MAX_BACKOFF: Duration = Duration::from_secs(60);
/// A run this long counts as healthy and resets the backoff.
const HEALTHY_RUN: Duration = Duration::from_secs(60);
/// How often to look again while another engine owns the socket.
const FOREIGN_CHECK: Duration = Duration::from_secs(30);

/// How to start the engine.
#[derive(Debug, Clone)]
pub struct SpeechCommand {
    /// The `sintra-speech` executable.
    pub binary: PathBuf,
    /// `sintra.toml`, passed on so both processes read the same `[speech]`.
    pub config: PathBuf,
    /// The Unix socket the engine serves and the core connects to.
    pub socket: PathBuf,
}

/// A supervised `sintra-speech` child. Dropping it kills the child.
pub struct SpeechProcess {
    task: JoinHandle<()>,
}

impl SpeechProcess {
    /// Starts supervising in the background. Must be called inside a Tokio
    /// runtime. When the socket already answers, for example because the
    /// engine runs as its own systemd unit, nothing is started.
    pub fn spawn(command: SpeechCommand) -> Self {
        Self {
            task: tokio::spawn(supervise(command)),
        }
    }
}

impl Drop for SpeechProcess {
    fn drop(&mut self) {
        // Aborting drops the child handle, and `kill_on_drop` ends the engine.
        self.task.abort();
    }
}

async fn supervise(command: SpeechCommand) {
    let mut backoff = MIN_BACKOFF;
    loop {
        if UnixStream::connect(&command.socket).await.is_ok() {
            tracing::info!(socket = %command.socket.display(), "a speech engine already serves the socket");
            tokio::time::sleep(FOREIGN_CHECK).await;
            continue;
        }
        let started = Instant::now();
        let spawned = Command::new(&command.binary)
            .arg("--config")
            .arg(&command.config)
            .arg("serve")
            .arg("--socket")
            .arg(&command.socket)
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .spawn();
        match spawned {
            Ok(mut child) => {
                tracing::info!(pid = child.id(), binary = %command.binary.display(), "sintra-speech started");
                match child.wait().await {
                    Ok(status) => tracing::warn!(%status, "sintra-speech exited"),
                    Err(error) => tracing::warn!(%error, "lost the sintra-speech child"),
                }
            }
            Err(error) => tracing::warn!(
                binary = %command.binary.display(),
                %error,
                "cannot start sintra-speech; set [speech] binary or install it next to sintra"
            ),
        }
        if started.elapsed() >= HEALTHY_RUN {
            backoff = MIN_BACKOFF;
        }
        tracing::info!(seconds = backoff.as_secs(), "restarting sintra-speech");
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(MAX_BACKOFF);
    }
}

#[cfg(test)]
mod tests {
    use super::{SpeechCommand, SpeechProcess};
    use std::time::Duration;

    #[tokio::test]
    async fn the_child_gets_the_config_and_socket_and_is_restarted() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("runs.log");
        // A stand-in engine that records its arguments and exits at once.
        let script = dir.path().join("fake-speech");
        std::fs::write(
            &script,
            format!("#!/bin/sh\necho \"$@\" >> {}\n", log.display()),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let process = SpeechProcess::spawn(SpeechCommand {
            binary: script,
            config: "/etc/sintra/sintra.toml".into(),
            socket: dir.path().join("speech.sock"),
        });
        // The first run is immediate, the restart follows after one second.
        tokio::time::sleep(Duration::from_millis(1500)).await;
        drop(process);
        let runs = std::fs::read_to_string(&log).unwrap();
        let lines: Vec<&str> = runs.lines().collect();
        assert_eq!(lines.len(), 2, "{runs}");
        assert!(lines[0].starts_with("--config /etc/sintra/sintra.toml serve --socket "));
    }
}
