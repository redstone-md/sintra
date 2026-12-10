//! Clips from video and podcast pages through yt-dlp, which music playback
//! already uses, and ffmpeg.

use crate::application::ports::Clipper;
use async_trait::async_trait;
use sintra_shared::DomainError;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;
use url::Url;

/// Longest yt-dlp run: it starts Python and may meet a slow site.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(90);
/// Largest download yt-dlp may start; a clip needs a few seconds of audio.
const MAX_FILESIZE: &str = "40M";

/// Downloads a section of a page's audio with yt-dlp, then cuts it to a
/// mono WAV with ffmpeg.
#[derive(Debug, Clone)]
pub struct YtDlpClipper {
    ytdlp: String,
    ffmpeg: String,
}

impl YtDlpClipper {
    /// `ytdlp` and `ffmpeg` are names on `PATH` or full paths.
    pub fn new(ytdlp: impl Into<String>, ffmpeg: impl Into<String>) -> Self {
        Self {
            ytdlp: ytdlp.into(),
            ffmpeg: ffmpeg.into(),
        }
    }
}

#[async_trait]
impl Clipper for YtDlpClipper {
    async fn clip(
        &self,
        url: &Url,
        start: Duration,
        length: Duration,
    ) -> Result<Vec<u8>, DomainError> {
        let work = tempfile::tempdir()
            .map_err(|e| DomainError::unavailable(format!("no temporary directory: {e}")))?;
        let (from, to) = (start.as_secs_f64(), (start + length).as_secs_f64());
        // "--" ends the options: the URL comes from a person or a page.
        let download = Command::new(&self.ytdlp)
            .args(["--no-playlist", "--no-warnings", "--quiet"])
            .args(["-f", "bestaudio/best", "--max-filesize", MAX_FILESIZE])
            .args(["--download-sections", &format!("*{from:.2}-{to:.2}")])
            .arg("-o")
            .arg(work.path().join("source.%(ext)s"))
            .arg("--")
            .arg(url.as_str())
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output();
        let output = tokio::time::timeout(DOWNLOAD_TIMEOUT, download)
            .await
            .map_err(|_| DomainError::unavailable("yt-dlp took too long"))?
            .map_err(|e| DomainError::unavailable(format!("cannot run {}: {e}", self.ytdlp)))?;
        if !output.status.success() {
            let reason = String::from_utf8_lossy(&output.stderr);
            let reason = reason.lines().last().unwrap_or("no audio found").trim();
            return Err(DomainError::invalid(format!("yt-dlp: {reason}")));
        }
        let source = std::fs::read_dir(work.path())
            .ok()
            .and_then(|mut dir| dir.find_map(|e| e.ok().map(|e| e.path())))
            .ok_or_else(|| DomainError::invalid("yt-dlp downloaded nothing"))?;
        let clip = work.path().join("clip.wav");
        let cut = Command::new(&self.ffmpeg)
            .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-i"])
            .arg(&source)
            .args(["-vn", "-t", &format!("{:.3}", length.as_secs_f64())])
            .args(["-ac", "1", "-ar", "48000", "-c:a", "pcm_s16le"])
            .arg(&clip)
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .status()
            .await
            .map_err(|e| DomainError::unavailable(format!("cannot run {}: {e}", self.ffmpeg)))?;
        if !cut.success() {
            return Err(DomainError::invalid(
                "ffmpeg cannot cut the downloaded audio",
            ));
        }
        tokio::fs::read(&clip)
            .await
            .map_err(|e| DomainError::unavailable(format!("cannot read the clip: {e}")))
    }
}
