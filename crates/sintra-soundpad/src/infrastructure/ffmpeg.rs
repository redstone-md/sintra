//! Decoding any audio file with ffmpeg, which music playback already needs.

use crate::application::ports::Decoder;
use crate::domain::audio::{Pcm, RATE};
use async_trait::async_trait;
use sintra_shared::DomainError;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

/// Longest decode: a ten-second clip takes well under a second, even on a Pi.
const TIMEOUT: Duration = Duration::from_secs(20);

/// Runs `ffmpeg` to turn a file into mono 32-bit float samples at [`RATE`].
#[derive(Debug, Clone)]
pub struct Ffmpeg {
    program: String,
}

impl Default for Ffmpeg {
    fn default() -> Self {
        Self::new("ffmpeg")
    }
}

impl Ffmpeg {
    /// ffmpeg as `program`, a name on `PATH` or a full path.
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
        }
    }
}

#[async_trait]
impl Decoder for Ffmpeg {
    async fn decode(&self, path: &Path, limit: Duration) -> Result<Pcm, DomainError> {
        let output = Command::new(&self.program)
            .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-i"])
            .arg(path)
            .args(["-vn", "-t", &format!("{:.3}", limit.as_secs_f64())])
            .args(["-ac", "1", "-ar", &RATE.to_string(), "-f", "f32le", "-"])
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output();
        let output = tokio::time::timeout(TIMEOUT, output)
            .await
            .map_err(|_| DomainError::unavailable("ffmpeg took too long"))?
            .map_err(|error| {
                DomainError::unavailable(format!("cannot run {}: {error}", self.program))
            })?;
        if !output.status.success() {
            let reason = String::from_utf8_lossy(&output.stderr);
            let reason = reason.lines().last().unwrap_or("unknown error").trim();
            return Err(DomainError::invalid(format!(
                "ffmpeg cannot read it: {reason}"
            )));
        }
        let samples = output
            .stdout
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]).clamp(-1.0, 1.0))
            .collect();
        Ok(Pcm::new(samples))
    }
}
