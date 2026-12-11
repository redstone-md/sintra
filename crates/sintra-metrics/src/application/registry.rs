//! Every series of the process, created on first use and capped in number,
//! and the reads the API serves.

use crate::application::clock::now_secs;
use crate::domain::key::SeriesKey;
use crate::domain::series::{Kind, Point, Series};
use crate::domain::window::{Layout, Window};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

/// Most series kept. Labels such as tool or model names are open-ended; past
/// the cap new series are dropped instead of growing memory.
pub const MAX_SERIES: usize = 512;

/// A shared series.
pub type SharedSeries = Arc<Mutex<Series>>;

/// The current value of a gauge, sampled into its series every second.
#[derive(Debug, Default)]
pub struct GaugeCell(AtomicU64);

impl GaugeCell {
    /// The value.
    pub fn get(&self) -> f64 {
        f64::from_bits(self.0.load(Ordering::Relaxed))
    }

    /// Sets the value.
    pub fn set(&self, value: f64) {
        self.0.store(value.to_bits(), Ordering::Relaxed);
    }

    /// Adds `delta`, which may be negative.
    pub fn add(&self, delta: f64) {
        let _ = self
            .0
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |bits| {
                Some((f64::from_bits(bits) + delta).to_bits())
            });
    }
}

/// A series read over a window.
#[derive(Debug, Clone, Serialize)]
pub struct SeriesView {
    /// Name and labels.
    #[serde(flatten)]
    pub key: SeriesKey,
    /// Kind.
    pub kind: Kind,
    /// Bucket size in seconds.
    pub step: u64,
    /// Buckets, oldest first.
    pub points: Vec<Point>,
}

/// A series summed up over a window.
#[derive(Debug, Clone, Serialize)]
pub struct SummaryRow {
    /// Name and labels.
    #[serde(flatten)]
    pub key: SeriesKey,
    /// Kind.
    pub kind: Kind,
    /// The whole window as one point.
    pub window: Point,
    /// Last gauge sample, or the count since start of a counter or histogram.
    pub total: f64,
    /// Sum of all histogram values since start.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_sum: Option<f64>,
}

/// The series store.
pub struct Registry {
    layout: Layout,
    series: RwLock<HashMap<SeriesKey, SharedSeries>>,
    gauges: RwLock<HashMap<SeriesKey, Arc<GaugeCell>>>,
}

impl Registry {
    /// An empty store keeping `retention_hours` of history.
    pub fn new(retention_hours: u32) -> Arc<Self> {
        Arc::new(Self {
            layout: Layout::new(retention_hours),
            series: RwLock::default(),
            gauges: RwLock::default(),
        })
    }

    /// The series for `key`, created as `kind` on first use; `None` once
    /// [`MAX_SERIES`] exist.
    pub fn entry(&self, key: &SeriesKey, kind: Kind) -> Option<SharedSeries> {
        if let Some(found) = read(&self.series).get(key) {
            return Some(found.clone());
        }
        let mut all = self.series.write().unwrap_or_else(PoisonError::into_inner);
        if all.len() >= MAX_SERIES && !all.contains_key(key) {
            return None;
        }
        let made = all
            .entry(key.clone())
            .or_insert_with(|| Arc::new(Mutex::new(Series::new(kind, &self.layout))));
        Some(made.clone())
    }

    /// Adds `delta` to a counter.
    pub fn add(&self, key: &SeriesKey, delta: f64) {
        self.record(key, Kind::Counter, delta);
    }

    /// Records one value of a histogram.
    pub fn observe(&self, key: &SeriesKey, value: f64) {
        self.record(key, Kind::Histogram, value);
    }

    fn record(&self, key: &SeriesKey, kind: Kind, value: f64) {
        if let Some(series) = self.entry(key, kind) {
            lock(&series).record(now_secs(), value);
        }
    }

    /// The cell of a gauge. Past the cap it is a cell nobody samples.
    pub fn gauge(&self, key: &SeriesKey) -> Arc<GaugeCell> {
        if let Some(cell) = read(&self.gauges).get(key) {
            return cell.clone();
        }
        let mut all = self.gauges.write().unwrap_or_else(PoisonError::into_inner);
        if all.len() >= MAX_SERIES && !all.contains_key(key) {
            return Arc::default();
        }
        all.entry(key.clone()).or_default().clone()
    }

    /// Writes every gauge's current value into its series at `now`.
    pub fn sample_gauges(&self, now: u64) {
        let cells: Vec<(SeriesKey, f64)> = read(&self.gauges)
            .iter()
            .map(|(k, c)| (k.clone(), c.get()))
            .collect();
        for (key, value) in cells {
            if let Some(series) = self.entry(&key, Kind::Gauge) {
                lock(&series).record(now, value);
            }
        }
    }

    /// The selected series over `window`; `last` keeps only that many of
    /// the newest buckets, as the live feed sends.
    pub fn query(
        &self,
        names: &[String],
        window: Window,
        now: u64,
        last: Option<u64>,
    ) -> Vec<SeriesView> {
        self.selected(names)
            .into_iter()
            .map(|(key, series)| {
                let series = lock(&series);
                let (step, points) = series.points(window, now, last);
                SeriesView {
                    key,
                    kind: series.kind(),
                    step,
                    points,
                }
            })
            .collect()
    }

    /// The selected series summed up over `window`.
    pub fn summary(&self, names: &[String], window: Window, now: u64) -> Vec<SummaryRow> {
        self.selected(names)
            .into_iter()
            .map(|(key, series)| {
                let series = lock(&series);
                let kind = series.kind();
                SummaryRow {
                    key,
                    kind,
                    window: series.whole(window, now),
                    total: series.total(),
                    total_sum: (kind == Kind::Histogram).then(|| series.total_sum()),
                }
            })
            .collect()
    }

    fn selected(&self, names: &[String]) -> Vec<(SeriesKey, SharedSeries)> {
        let mut found: Vec<(SeriesKey, SharedSeries)> = read(&self.series)
            .iter()
            .filter(|(k, _)| k.selected_by(names))
            .map(|(k, s)| (k.clone(), s.clone()))
            .collect();
        found.sort_by(|a, b| a.0.cmp(&b.0));
        found
    }
}

fn read<T>(lock: &RwLock<T>) -> std::sync::RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(PoisonError::into_inner)
}

/// Locks a series; a panic while recording leaves numbers, not broken state.
pub fn lock(series: &SharedSeries) -> std::sync::MutexGuard<'_, Series> {
    series.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::Registry;
    use crate::domain::key::SeriesKey;
    use crate::domain::window::Window;

    #[test]
    fn a_quarter_hour_of_latencies_reads_as_ten_second_percentiles() {
        let registry = Registry::new(24);
        let key = SeriesKey::new("voice.first_audio_ms");
        let series = registry.entry(&key, crate::domain::series::Kind::Histogram);
        let series = series.unwrap();
        let now = 1_000_000;
        for i in 0..20 {
            super::lock(&series).record(now - 30 + i, 800.0 + i as f64 * 10.0);
        }
        let views = registry.query(&["voice.".into()], Window::Quarter, now, None);
        let view = &views[0];
        assert_eq!((view.step, view.points.len()), (10, 90));
        let filled: Vec<u64> = view
            .points
            .iter()
            .filter_map(|p| p.n)
            .filter(|n| *n > 0)
            .collect();
        assert_eq!(filled.iter().sum::<u64>(), 20);
        let whole = &registry.summary(&[], Window::Quarter, now)[0].window;
        assert_eq!(whole.n, Some(20));
        assert!((850.0..=960.0).contains(&whole.p50.unwrap()));
        assert!(
            registry
                .query(&["llm.".into()], Window::Day, now, None)
                .is_empty()
        );
    }
}
