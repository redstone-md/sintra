//! A recorder for a process whose numbers another process keeps: the speech
//! engine records here, and the core drains it over the speech socket.

use crate::application::registry::Registry;
use crate::domain::key::SeriesKey;
use metrics::{
    Counter, CounterFn, Gauge, Histogram, HistogramFn, Key, KeyName, Metadata, Recorder,
    SharedString, Unit,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// Values one histogram keeps between drains; the rest are dropped, so a
/// core that stops asking cannot grow the engine's memory.
pub const MAX_VALUES: usize = 256;

/// Recorded since the last drain.
#[derive(Debug, Clone, PartialEq)]
pub struct Exported {
    /// Name and labels.
    pub key: SeriesKey,
    /// True for histogram values, false for one summed counter increment.
    pub histogram: bool,
    /// The values.
    pub values: Vec<f64>,
}

#[derive(Default)]
struct Pending {
    counters: HashMap<SeriesKey, f64>,
    values: HashMap<SeriesKey, Vec<f64>>,
}

/// Keeps counters and histogram values until [`drain`](Self::drain).
#[derive(Default)]
pub struct Exporter {
    pending: Mutex<Pending>,
}

impl Exporter {
    /// An exporter to install with [`ExportRecorder`].
    pub fn new() -> Arc<Self> {
        Arc::default()
    }

    /// Takes everything recorded since the last call.
    pub fn drain(&self) -> Vec<Exported> {
        let pending = std::mem::take(&mut *self.lock());
        let counters = pending.counters.into_iter().map(|(key, sum)| Exported {
            key,
            histogram: false,
            values: vec![sum],
        });
        let values = pending.values.into_iter().map(|(key, values)| Exported {
            key,
            histogram: true,
            values,
        });
        counters.chain(values).collect()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Pending> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Registry {
    /// Adds what another process exported, under the names it used.
    pub fn absorb(&self, exported: Vec<Exported>) {
        for item in exported {
            for value in item.values {
                if item.histogram {
                    self.observe(&item.key, value);
                } else {
                    self.add(&item.key, value);
                }
            }
        }
    }
}

/// The `metrics` recorder over an [`Exporter`]. Gauges are not exported:
/// the core samples the engine's process itself.
pub struct ExportRecorder(pub Arc<Exporter>);

impl ExportRecorder {
    /// Makes it the process-wide recorder.
    pub fn install(self) -> Result<(), metrics::SetRecorderError<Self>> {
        metrics::set_global_recorder(self)
    }

    fn handle(&self, key: &Key) -> Arc<ExportHandle> {
        Arc::new(ExportHandle {
            exporter: self.0.clone(),
            key: SeriesKey::from_metrics(key),
        })
    }
}

impl Recorder for ExportRecorder {
    fn describe_counter(&self, _: KeyName, _: Option<Unit>, _: SharedString) {}
    fn describe_gauge(&self, _: KeyName, _: Option<Unit>, _: SharedString) {}
    fn describe_histogram(&self, _: KeyName, _: Option<Unit>, _: SharedString) {}

    fn register_counter(&self, key: &Key, _: &Metadata<'_>) -> Counter {
        Counter::from_arc(self.handle(key))
    }

    fn register_gauge(&self, _: &Key, _: &Metadata<'_>) -> Gauge {
        Gauge::noop()
    }

    fn register_histogram(&self, key: &Key, _: &Metadata<'_>) -> Histogram {
        Histogram::from_arc(self.handle(key))
    }
}

struct ExportHandle {
    exporter: Arc<Exporter>,
    key: SeriesKey,
}

impl CounterFn for ExportHandle {
    fn increment(&self, value: u64) {
        *self
            .exporter
            .lock()
            .counters
            .entry(self.key.clone())
            .or_default() += value as f64;
    }

    fn absolute(&self, _value: u64) {}
}

impl HistogramFn for ExportHandle {
    fn record(&self, value: f64) {
        let mut pending = self.exporter.lock();
        let values = pending.values.entry(self.key.clone()).or_default();
        if values.len() < MAX_VALUES {
            values.push(value);
        }
    }
}
