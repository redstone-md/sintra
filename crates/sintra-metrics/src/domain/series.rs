//! One time series: its rings at several resolutions and the points a
//! window of it reads as.

use crate::domain::ring::{Ring, Slot};
use crate::domain::slot::{Distribution, Scalar};
use crate::domain::window::{Layout, MAX_POINTS, Window};
use serde::Serialize;

/// How a series is recorded and read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A level sampled every second, such as CPU or memory.
    Gauge,
    /// Events or amounts added up, such as errors or busy milliseconds.
    Counter,
    /// A distribution of values, such as latencies, read as percentiles.
    Histogram,
}

/// One bucket of a series. Gauges fill `v` (mean) and `max`, counters `v`
/// (sum in the bucket), histograms `n`, the percentiles and `sum`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Point {
    /// Bucket start, unix seconds.
    pub t: u64,
    /// Mean of a gauge or sum of a counter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v: Option<f64>,
    /// Largest gauge sample.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// Values in a histogram bucket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<u64>,
    /// Median.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p50: Option<f64>,
    /// 90th percentile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p90: Option<f64>,
    /// 99th percentile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p99: Option<f64>,
    /// Sum of the histogram's values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sum: Option<f64>,
}

/// Turns a slot into a point.
trait ToPoint: Slot {
    fn point(&self, kind: Kind, t: u64) -> Point;
}

impl ToPoint for Scalar {
    fn point(&self, kind: Kind, t: u64) -> Point {
        match kind {
            Kind::Counter => Point {
                t,
                v: Some(self.sum),
                ..Point::default()
            },
            _ => Point {
                t,
                v: self.mean(),
                max: self.mean().map(|_| self.max),
                ..Point::default()
            },
        }
    }
}

impl ToPoint for Distribution {
    fn point(&self, _kind: Kind, t: u64) -> Point {
        let n = self.count();
        Point {
            t,
            n: Some(n),
            p50: self.quantile(0.5),
            p90: self.quantile(0.9),
            p99: self.quantile(0.99),
            sum: (n > 0).then(|| self.sum()),
            ..Point::default()
        }
    }
}

/// Rings of one slot type, finest first.
#[derive(Debug)]
struct Tiers<S>(Vec<Ring<S>>);

impl<S: ToPoint> Tiers<S> {
    fn new(layout: &[(u64, usize)]) -> Self {
        Self(layout.iter().map(|&(s, n)| Ring::new(s, n)).collect())
    }

    fn record(&mut self, t: u64, apply: impl Fn(&mut S)) {
        for ring in &mut self.0 {
            if let Some(slot) = ring.slot_mut(t) {
                apply(slot);
            }
        }
    }

    /// The finest ring that covers `secs`, and the bucket size for it.
    fn pick(&self, secs: u64) -> (&Ring<S>, u64) {
        let ring = self
            .0
            .iter()
            .find(|r| r.span() >= secs)
            .unwrap_or_else(|| self.0.last().expect("a series has at least one ring"));
        let step = ring.step();
        let wanted = secs.div_ceil(MAX_POINTS);
        (ring, wanted.div_ceil(step).max(1) * step)
    }

    fn points(&self, kind: Kind, window: Window, now: u64, last: Option<u64>) -> (u64, Vec<Point>) {
        let (ring, bucket) = self.pick(window.secs());
        let count = last.unwrap_or(window.secs() / bucket);
        let points = ring
            .buckets(now, bucket, count)
            .iter()
            .map(|(t, slot)| slot.point(kind, *t))
            .collect();
        (bucket, points)
    }

    fn whole(&self, kind: Kind, window: Window, now: u64) -> Point {
        let (ring, bucket) = self.pick(window.secs());
        let mut merged = S::default();
        for (_, slot) in ring.buckets(now, bucket, window.secs() / bucket) {
            merged.merge(&slot);
        }
        merged.point(kind, now.saturating_sub(window.secs()))
    }
}

#[derive(Debug)]
enum Body {
    Scalar(Tiers<Scalar>),
    Histogram(Tiers<Distribution>),
}

/// A series with its running totals.
#[derive(Debug)]
pub struct Series {
    kind: Kind,
    body: Body,
    /// Last gauge sample, or the counter's or histogram's count since start.
    total: f64,
    /// Sum of all histogram values since start.
    total_sum: f64,
}

impl Series {
    /// An empty series of `kind` with rings per `layout`.
    pub fn new(kind: Kind, layout: &Layout) -> Self {
        let body = match kind {
            Kind::Histogram => Body::Histogram(Tiers::new(&layout.histogram)),
            _ => Body::Scalar(Tiers::new(&layout.scalar)),
        };
        Self {
            kind,
            body,
            total: 0.0,
            total_sum: 0.0,
        }
    }

    /// The series' kind.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// Records `value` at unix second `t`.
    pub fn record(&mut self, t: u64, value: f64) {
        match &mut self.body {
            Body::Scalar(tiers) => {
                tiers.record(t, |s| s.add(value));
                self.total = match self.kind {
                    Kind::Counter => self.total + value,
                    _ => value,
                };
            }
            Body::Histogram(tiers) => {
                tiers.record(t, |s| s.record(value));
                self.total += 1.0;
                self.total_sum += value;
            }
        }
    }

    /// The window as buckets, oldest first, and the bucket size in seconds;
    /// `last` limits it to that many newest buckets.
    pub fn points(&self, window: Window, now: u64, last: Option<u64>) -> (u64, Vec<Point>) {
        match &self.body {
            Body::Scalar(t) => t.points(self.kind, window, now, last),
            Body::Histogram(t) => t.points(self.kind, window, now, last),
        }
    }

    /// The whole window as one point.
    pub fn whole(&self, window: Window, now: u64) -> Point {
        match &self.body {
            Body::Scalar(t) => t.whole(self.kind, window, now),
            Body::Histogram(t) => t.whole(self.kind, window, now),
        }
    }

    /// The last gauge sample, or the count since start of a counter or
    /// histogram.
    pub fn total(&self) -> f64 {
        self.total
    }

    /// Sum of all histogram values since start.
    pub fn total_sum(&self) -> f64 {
        self.total_sum
    }
}
