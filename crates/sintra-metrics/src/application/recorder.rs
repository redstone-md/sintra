//! The `metrics` facade's recorder: every `counter!`, `gauge!` and
//! `histogram!` in the workspace lands in the [`Registry`].

use crate::application::clock::now_secs;
use crate::application::registry::{GaugeCell, Registry, SharedSeries, lock};
use crate::domain::key::SeriesKey;
use crate::domain::series::Kind;
use metrics::{
    Counter, CounterFn, Gauge, GaugeFn, Histogram, HistogramFn, Key, KeyName, Metadata, Recorder,
    SharedString, Unit,
};
use std::sync::Arc;

/// Records into a registry.
pub struct RegistryRecorder {
    registry: Arc<Registry>,
}

impl RegistryRecorder {
    /// A recorder over `registry`.
    pub fn new(registry: Arc<Registry>) -> Self {
        Self { registry }
    }

    /// Makes it the process-wide recorder. Fails when one is set already,
    /// which only happens when a binary starts twice in one process.
    pub fn install(self) -> Result<(), metrics::SetRecorderError<Self>> {
        metrics::set_global_recorder(self)
    }

    fn handle(&self, key: &Key, kind: Kind) -> Arc<SeriesHandle> {
        Arc::new(SeriesHandle(
            self.registry.entry(&SeriesKey::from_metrics(key), kind),
        ))
    }
}

impl Recorder for RegistryRecorder {
    // Names and units are documented in docs/metrics.md, not at runtime.
    fn describe_counter(&self, _: KeyName, _: Option<Unit>, _: SharedString) {}
    fn describe_gauge(&self, _: KeyName, _: Option<Unit>, _: SharedString) {}
    fn describe_histogram(&self, _: KeyName, _: Option<Unit>, _: SharedString) {}

    fn register_counter(&self, key: &Key, _: &Metadata<'_>) -> Counter {
        Counter::from_arc(self.handle(key, Kind::Counter))
    }

    fn register_gauge(&self, key: &Key, _: &Metadata<'_>) -> Gauge {
        Gauge::from_arc(Arc::new(CellHandle(
            self.registry.gauge(&SeriesKey::from_metrics(key)),
        )))
    }

    fn register_histogram(&self, key: &Key, _: &Metadata<'_>) -> Histogram {
        Histogram::from_arc(self.handle(key, Kind::Histogram))
    }
}

/// A counter or histogram writing into its series; `None` past the cap.
struct SeriesHandle(Option<SharedSeries>);

impl SeriesHandle {
    fn record(&self, value: f64) {
        if let Some(series) = &self.0 {
            lock(series).record(now_secs(), value);
        }
    }
}

impl CounterFn for SeriesHandle {
    fn increment(&self, value: u64) {
        self.record(value as f64);
    }

    // Counters here count increments per slot; nothing sets an absolute value.
    fn absolute(&self, _value: u64) {}
}

impl HistogramFn for SeriesHandle {
    fn record(&self, value: f64) {
        SeriesHandle::record(self, value);
    }
}

struct CellHandle(Arc<GaugeCell>);

impl GaugeFn for CellHandle {
    fn increment(&self, value: f64) {
        self.0.add(value);
    }

    fn decrement(&self, value: f64) {
        self.0.add(-value);
    }

    fn set(&self, value: f64) {
        self.0.set(value);
    }
}
