//! Runs `sintra-speech` commands for the dashboard: downloads, which the
//! engine verifies against its pinned hashes, and previews. A preview loads
//! the voice in a short-lived process, so it works while the engine is
//! stopped and never unloads a voice the engine is speaking with.

use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

/// Longest a preview may take: a cold voice load on a Pi plus synthesis.
const PREVIEW_TIMEOUT: Duration = Duration::from_secs(60);

/// The `sintra-speech` executable and the configuration it reads.
#[derive(Debug, Clone)]
pub struct EngineCli {
    binary: PathBuf,
    config: PathBuf,
}

impl EngineCli {
    /// Commands run `binary --config config ...`.
    pub fn new(binary: PathBuf, config: PathBuf) -> Self {
        Self { binary, config }
    }

    /// Downloads and installs one model; the error is the engine's last line.
    pub async fn download(&self, name: &str) -> Result<(), String> {
        let output = self
            .command()
            .args(["models", "download", name])
            .output()
            .await
            .map_err(|e| self.cannot_start(&e))?;
        if output.status.success() {
            return Ok(());
        }
        Err(last_line(&output.stderr).unwrap_or_else(|| format!("exited with {}", output.status)))
    }

    /// Synthesizes `text` with `voice` at `speed` and returns the WAV file.
    pub async fn say(&self, voice: &str, speed: f32, text: &str) -> Result<Vec<u8>, String> {
        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        let wav = dir.path().join("preview.wav");
        let speed = format!("{speed:.2}");
        let run = self
            .command()
            .args(["say", "--voice", voice, "--speed", &speed, "-o"])
            .arg(&wav)
            .arg(text)
            .output();
        let output = tokio::time::timeout(PREVIEW_TIMEOUT, run)
            .await
            .map_err(|_| "the preview took too long".to_string())?
            .map_err(|e| self.cannot_start(&e))?;
        if !output.status.success() {
            return Err(last_line(&output.stderr)
                .unwrap_or_else(|| format!("exited with {}", output.status)));
        }
        tokio::fs::read(&wav).await.map_err(|e| e.to_string())
    }

    fn command(&self) -> Command {
        let mut command = Command::new(&self.binary);
        command
            .arg("--config")
            .arg(&self.config)
            // Plain errors only, without colour codes.
            .env("SINTRA_LOG", "error")
            .env("NO_COLOR", "1")
            .stdin(Stdio::null())
            .kill_on_drop(true);
        command
    }

    fn cannot_start(&self, error: &std::io::Error) -> String {
        format!("cannot run {}: {error}", self.binary.display())
    }
}

/// The last non-empty line of a process's output: the engine prints its
/// error there.
fn last_line(output: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(output);
    let line = text.lines().rev().find(|l| !l.trim().is_empty())?;
    Some(line.trim().chars().take(300).collect())
}
