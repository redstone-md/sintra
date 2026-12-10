//! YouTube and SoundCloud search through the `yt-dlp` program.

use crate::domain::query::{MusicQuery, SourceKind};
use crate::domain::source::{MusicSource, Track};
use async_trait::async_trait;
use serde::Deserialize;
use sintra_shared::DomainError;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

/// Longest search; yt-dlp starts Python and may hit a slow site.
const SEARCH_TIMEOUT: Duration = Duration::from_secs(25);

/// One line of `yt-dlp --dump-json --flat-playlist`.
#[derive(Debug, Deserialize)]
struct Entry {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    webpage_url: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    is_live: Option<bool>,
}

/// Runs `yt-dlp` to find tracks; playback runs it again for the stream URL.
pub struct YtDlp {
    program: String,
    kind: SourceKind,
}

impl YtDlp {
    /// A YouTube source (`ytsearch`).
    pub fn youtube(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            kind: SourceKind::YouTube,
        }
    }

    /// A SoundCloud source (`scsearch`).
    pub fn soundcloud(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            kind: SourceKind::SoundCloud,
        }
    }

    /// A source for direct page or stream URLs, which yt-dlp resolves too.
    pub fn urls(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            kind: SourceKind::Url,
        }
    }

    /// The yt-dlp target: the URL itself, or a search expression.
    fn target(&self, query: &MusicQuery, limit: usize) -> String {
        let text = query.text.trim();
        if query.is_url() {
            return text.to_owned();
        }
        let prefix = match self.kind {
            SourceKind::SoundCloud => "scsearch",
            _ => "ytsearch",
        };
        format!("{prefix}{limit}:{text}")
    }
}

/// Tracks from yt-dlp's JSON lines; lines it could not describe are skipped.
fn parse(stdout: &str, kind: SourceKind) -> Vec<Track> {
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Entry>(line).ok())
        .filter_map(|entry| {
            let locator = entry.webpage_url.or(entry.url)?;
            // The locator comes from remote content and is later handed to
            // yt-dlp as an argument; anything but a web URL could be read as
            // an option such as `--cookies=<path>`.
            if !is_web_url(&locator) {
                return None;
            }
            Some(Track {
                title: entry.title.unwrap_or_else(|| locator.clone()),
                source: kind,
                locator,
                live: entry.is_live.unwrap_or(false),
            })
        })
        .collect()
}

/// Whether `locator` is an http(s) URL, the only kind of locator played.
fn is_web_url(locator: &str) -> bool {
    locator.starts_with("http://") || locator.starts_with("https://")
}

#[async_trait]
impl MusicSource for YtDlp {
    fn kind(&self) -> SourceKind {
        self.kind
    }

    fn accepts(&self, query: &MusicQuery) -> bool {
        match self.kind {
            SourceKind::Url => query.is_url(),
            _ => !query.text.trim().is_empty(),
        }
    }

    async fn search(&self, query: &MusicQuery, limit: usize) -> Result<Vec<Track>, DomainError> {
        let target = self.target(query, limit.max(1));
        let child = Command::new(&self.program)
            .args([
                "--dump-json",
                "--flat-playlist",
                "--no-warnings",
                "--ignore-config",
            ])
            // "--" so a query starting with a dash is never read as an option.
            .arg("--")
            .arg(&target)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => DomainError::unavailable(format!(
                    "{} is not installed; install yt-dlp to play YouTube and SoundCloud",
                    self.program
                )),
                _ => DomainError::unavailable(format!("cannot run {}: {e}", self.program)),
            })?;
        let output = tokio::time::timeout(SEARCH_TIMEOUT, child.wait_with_output())
            .await
            .map_err(|_| DomainError::unavailable("yt-dlp search timed out"))?
            .map_err(|e| DomainError::unavailable(format!("yt-dlp failed: {e}")))?;
        let found = parse(&String::from_utf8_lossy(&output.stdout), self.kind);
        if found.is_empty() && !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let reason = stderr
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("");
            tracing::debug!(%reason, "yt-dlp search failed");
            return Err(DomainError::unavailable("yt-dlp found nothing playable"));
        }
        Ok(found.into_iter().take(limit.max(1)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::{YtDlp, parse};
    use crate::domain::query::{MusicQuery, SourceKind};
    use crate::domain::source::MusicSource;

    #[test]
    fn searches_use_the_site_prefix_and_urls_pass_through() {
        let yt = YtDlp::youtube("yt-dlp");
        assert_eq!(
            yt.target(&MusicQuery::new("кино группа крови"), 3),
            "ytsearch3:кино группа крови"
        );
        let sc = YtDlp::soundcloud("yt-dlp");
        assert_eq!(sc.target(&MusicQuery::new("lofi"), 1), "scsearch1:lofi");
        let url = "https://youtu.be/abc";
        assert_eq!(yt.target(&MusicQuery::new(url), 1), url);
    }

    #[test]
    fn json_lines_become_tracks() {
        let out = concat!(
            r#"{"title":"Song","webpage_url":"https://www.youtube.com/watch?v=1","is_live":false}"#,
            "\nnot json\n",
            r#"{"url":"https://soundcloud.com/a/b"}"#,
            "\n",
            r#"{"title":"Evil","url":"--cookies=/x"}"#,
            "\n",
            r#"{"title":"Bare id","url":"dQw4w9WgXcQ"}"#
        );
        let tracks = parse(out, SourceKind::SoundCloud);
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].title, "Song");
        assert_eq!(tracks[1].title, "https://soundcloud.com/a/b");
    }

    #[tokio::test]
    async fn a_missing_program_gives_a_clear_error() {
        let yt = YtDlp::youtube("sintra-test-no-such-yt-dlp");
        let error = yt.search(&MusicQuery::new("jazz"), 1).await.unwrap_err();
        assert!(
            error.message().contains("not installed"),
            "{}",
            error.message()
        );
    }
}
