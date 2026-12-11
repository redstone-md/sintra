//! Reads of the metrics store and the live feed for the dashboard.

use crate::domain::error::GatewayError;
use crate::domain::metrics::{SeriesResponse, SummaryResponse, TickEvent};
use sintra_metrics::{Feed, Hub, LiveSnapshot, Registry, Window, now_secs, prometheus};
use std::sync::Arc;
use tokio::sync::broadcast;

/// The store and the feed, when `[metrics] enabled`.
struct Live {
    registry: Arc<Registry>,
    hub: Arc<Hub>,
}

/// The `/metrics` use cases.
pub struct MetricsService {
    live: Option<Live>,
    prometheus: bool,
}

impl MetricsService {
    /// Serves `registry` and `hub`; `prometheus` turns on `GET /metrics`.
    pub fn new(registry: Arc<Registry>, hub: Arc<Hub>, prometheus: bool) -> Self {
        Self {
            live: Some(Live { registry, hub }),
            prometheus,
        }
    }

    /// Metrics are off: every endpoint answers 404.
    pub fn disabled() -> Self {
        Self {
            live: None,
            prometheus: false,
        }
    }

    fn live(&self) -> Result<&Live, GatewayError> {
        self.live
            .as_ref()
            .ok_or_else(|| GatewayError::NotFound("metrics are disabled".into()))
    }

    /// The selected series over `window`.
    pub fn series(&self, names: &[String], window: Window) -> Result<SeriesResponse, GatewayError> {
        let now = now_secs();
        Ok(SeriesResponse {
            window,
            now,
            series: self.live()?.registry.query(names, window, now, None),
        })
    }

    /// The selected series summed up over `window`.
    pub fn summary(
        &self,
        names: &[String],
        window: Window,
    ) -> Result<SummaryResponse, GatewayError> {
        let now = now_secs();
        Ok(SummaryResponse {
            window,
            now,
            series: self.live()?.registry.summary(names, window, now),
        })
    }

    /// What is happening now.
    pub fn snapshot(&self) -> Result<LiveSnapshot, GatewayError> {
        Ok(self.live()?.hub.snapshot())
    }

    /// The live feed from now on, with the state to start from.
    pub fn subscribe(&self) -> Result<(LiveSnapshot, broadcast::Receiver<Feed>), GatewayError> {
        let live = self.live()?;
        let feed = live.hub.subscribe();
        Ok((live.hub.snapshot(), feed))
    }

    /// The newest two buckets of the selected series: the one being filled
    /// and the one just closed, whose last values may have come after the
    /// previous tick.
    pub fn tick(
        &self,
        t: u64,
        names: &[String],
        window: Window,
    ) -> Result<TickEvent, GatewayError> {
        Ok(TickEvent {
            t,
            series: self.live()?.registry.query(names, window, t, Some(2)),
        })
    }

    /// Everything in the Prometheus text format, when it is turned on.
    pub fn prometheus(&self) -> Result<String, GatewayError> {
        let live = self
            .live()
            .ok()
            .filter(|_| self.prometheus)
            .ok_or_else(|| {
                GatewayError::NotFound("set [metrics] prometheus = true to serve /metrics".into())
            })?;
        let rows = live.registry.summary(&[], Window::Quarter, now_secs());
        Ok(prometheus::render(&rows))
    }
}
