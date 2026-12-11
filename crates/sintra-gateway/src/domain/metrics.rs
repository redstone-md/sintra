//! Requests and responses of `/api/v1/metrics`.

use crate::domain::error::GatewayError;
use serde::{Deserialize, Serialize};
use sintra_metrics::{SeriesView, SummaryRow, Window};

/// Most names one query may select.
pub const MAX_NAMES: usize = 64;
/// Longest accepted name.
const MAX_NAME_LEN: usize = 80;

/// Query string of the series, summary and stream endpoints.
#[derive(Debug, Default, Deserialize)]
pub struct MetricsQuery {
    /// Comma-separated names; an entry ending in `.` selects a family.
    pub names: Option<String>,
    /// `15m`, `1h` or `24h`.
    pub window: Option<String>,
}

impl MetricsQuery {
    /// The checked names and window.
    pub fn parse(&self) -> Result<(Vec<String>, Window), GatewayError> {
        let window = match self.window.as_deref() {
            None | Some("") => Window::default(),
            Some(text) => Window::parse(text).ok_or_else(|| {
                GatewayError::InvalidQuery("window must be 15m, 1h or 24h".into())
            })?,
        };
        let names: Vec<String> = self
            .names
            .as_deref()
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .collect();
        let valid = |n: &String| {
            n.len() <= MAX_NAME_LEN
                && n.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._".contains(c))
        };
        if names.len() > MAX_NAMES || !names.iter().all(valid) {
            return Err(GatewayError::InvalidQuery(format!(
                "names must be at most {MAX_NAMES} dotted lowercase names"
            )));
        }
        Ok((names, window))
    }
}

/// `GET /api/v1/metrics/series`.
#[derive(Debug, Serialize)]
pub struct SeriesResponse {
    /// The window read.
    pub window: Window,
    /// Server time, unix seconds.
    pub now: u64,
    /// The series, sorted by name and labels.
    pub series: Vec<SeriesView>,
}

/// `GET /api/v1/metrics/summary`.
#[derive(Debug, Serialize)]
pub struct SummaryResponse {
    /// The window summed up.
    pub window: Window,
    /// Server time, unix seconds.
    pub now: u64,
    /// One row per series.
    pub series: Vec<SummaryRow>,
}

/// A `tick` event of the stream: the newest buckets of the selected series.
#[derive(Debug, Serialize)]
pub struct TickEvent {
    /// The second sampled, unix seconds.
    pub t: u64,
    /// The selected series with their two newest buckets.
    pub series: Vec<SeriesView>,
}
