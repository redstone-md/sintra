//! The time windows the dashboard shows, and how many points each gets.

use serde::{Deserialize, Serialize};

/// Most points a chart gets for one series: enough for a smooth line on a
/// wide screen, few enough to send every second.
pub const MAX_POINTS: u64 = 180;

/// A window of recent time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Window {
    /// The last 15 minutes.
    #[default]
    #[serde(rename = "15m")]
    Quarter,
    /// The last hour.
    #[serde(rename = "1h")]
    Hour,
    /// The last 24 hours.
    #[serde(rename = "24h")]
    Day,
}

impl Window {
    /// Length in seconds.
    pub fn secs(self) -> u64 {
        match self {
            Self::Quarter => 900,
            Self::Hour => 3_600,
            Self::Day => 86_400,
        }
    }

    /// Parses `15m`, `1h` or `24h`.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "15m" => Some(Self::Quarter),
            "1h" => Some(Self::Hour),
            "24h" => Some(Self::Day),
            _ => None,
        }
    }
}

/// Slot sizes and counts of the rings behind each kind of series.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// Rings of gauges and counters: `(seconds per slot, slots)`.
    pub scalar: Vec<(u64, usize)>,
    /// Rings of latency distributions, coarser because each slot is a
    /// histogram and latencies are sparse.
    pub histogram: Vec<(u64, usize)>,
}

impl Layout {
    /// Rings that keep `retention_hours` of history.
    pub fn new(retention_hours: u32) -> Self {
        let hours = retention_hours.max(1) as usize;
        Self {
            scalar: vec![(1, 900), (60, hours * 60)],
            histogram: vec![(10, 90), (60, 60), (600, hours * 6)],
        }
    }
}

impl Default for Layout {
    fn default() -> Self {
        Self::new(24)
    }
}
