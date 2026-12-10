//! The `/watches` responses.

use serde::Serialize;
use sintra_scheduler::{Extract, Watch, WatchState};

/// The watches as the dashboard sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WatchesDto {
    /// Whether `[watch] enabled` is on.
    pub enabled: bool,
    /// Every watch, active ones first.
    pub watches: Vec<WatchDto>,
}

/// One watch; header values and the address's query never leave the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WatchDto {
    /// The watch number.
    pub id: i64,
    /// Its short name.
    pub label: String,
    /// The address without its query.
    pub url: String,
    /// `text`, `json`, `css` or `regex`.
    pub extract: &'static str,
    /// The pointer, selector or pattern.
    pub path: Option<String>,
    /// The browser tab it reads instead of fetching, such as `t1`.
    pub tab: Option<String>,
    /// Names of the extra request headers.
    pub headers: Vec<String>,
    /// What the agent does on a change.
    pub instruction: String,
    /// Who made it.
    pub owner: String,
    /// The channel it speaks in; `None` for the dashboard and the CLI.
    pub channel: Option<String>,
    /// Whether it speaks in a voice room.
    pub voice: bool,
    /// Where it is in its life.
    pub state: WatchState,
    /// Seconds between checks.
    pub every_seconds: u64,
    /// When it was made, RFC 3339.
    pub created_at: String,
    /// When it ends on its own.
    pub expires_at: String,
    /// The last check.
    pub last_check: Option<String>,
    /// The last change seen.
    pub last_change: Option<String>,
    /// Changes reported so far.
    pub changes: u32,
    /// Failed checks in a row.
    pub failures: u32,
    /// Why the last check failed.
    pub last_error: Option<String>,
}

impl From<&Watch> for WatchDto {
    fn from(watch: &Watch) -> Self {
        let (extract, path) = match &watch.source.extract {
            Extract::Text => ("text", None),
            Extract::Json(pointer) => ("json", Some(pointer.clone())),
            Extract::Css(selector) => ("css", Some(selector.clone())),
            Extract::Regex(pattern) => ("regex", Some(pattern.clone())),
        };
        let time = |t: jiff::Timestamp| t.to_string();
        Self {
            id: watch.id.0,
            label: watch.label.clone(),
            url: watch.source.shown_url().to_owned(),
            extract,
            path,
            tab: watch.source.tab.clone(),
            headers: watch.source.headers.keys().cloned().collect(),
            instruction: watch.instruction.clone(),
            owner: watch.owner.id.to_string(),
            channel: watch.spot.channel.as_ref().map(ToString::to_string),
            voice: watch.spot.voice.is_some(),
            state: watch.state,
            every_seconds: watch.interval_seconds,
            created_at: time(watch.created_at),
            expires_at: time(watch.expires_at),
            last_check: watch.last_check.map(time),
            last_change: watch.last_change.map(time),
            changes: watch.changes,
            failures: watch.failures,
            last_error: watch.last_error.clone(),
        }
    }
}
