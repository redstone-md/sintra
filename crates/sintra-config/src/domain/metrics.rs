//! Metrics: load and latency kept in memory for the dashboard's Monitoring
//! page, and an optional Prometheus text endpoint.

use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// The `[metrics]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct MetricsConfig {
    /// Record load and latency and serve them to the dashboard.
    pub enabled: bool,
    /// Hours of history kept in memory; a smaller value saves memory on a Pi.
    pub retention_hours: u32,
    /// Serve `GET /metrics` in the Prometheus text format, behind the
    /// gateway token.
    pub prometheus: bool,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            retention_hours: 24,
            prometheus: false,
        }
    }
}

impl MetricsConfig {
    /// Allowed `retention_hours`: the dashboard's longest window is a day.
    pub const RETENTION: RangeInclusive<u32> = 1..=24;

    /// Checks the ranges.
    pub fn validate(&self) -> Result<(), String> {
        if Self::RETENTION.contains(&self.retention_hours) {
            Ok(())
        } else {
            Err(format!(
                "metrics.retention_hours must be between {} and {}",
                Self::RETENTION.start(),
                Self::RETENTION.end()
            ))
        }
    }
}
