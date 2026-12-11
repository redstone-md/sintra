//! What one time slot of a series holds.

use crate::domain::ring::Slot;
use hdrhistogram::Histogram;

/// Samples of a gauge or increments of a counter within one slot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scalar {
    /// Sum of the values.
    pub sum: f64,
    /// How many values.
    pub count: u32,
    /// Largest value.
    pub max: f64,
}

impl Scalar {
    /// Adds one value.
    pub fn add(&mut self, value: f64) {
        self.max = if self.count == 0 {
            value
        } else {
            self.max.max(value)
        };
        self.sum += value;
        self.count = self.count.saturating_add(1);
    }

    /// The mean, `None` for an empty slot.
    pub fn mean(&self) -> Option<f64> {
        (self.count > 0).then(|| self.sum / f64::from(self.count))
    }
}

impl Slot for Scalar {
    fn merge(&mut self, other: &Self) {
        if other.count == 0 {
            return;
        }
        self.max = if self.count == 0 {
            other.max
        } else {
            self.max.max(other.max)
        };
        self.sum += other.sum;
        self.count = self.count.saturating_add(other.count);
    }
}

/// Highest value a distribution tells apart: ten minutes in milliseconds.
/// Larger values are counted at this value.
pub const HIGHEST: u64 = 600_000;

/// A latency distribution within one slot. The histogram is allocated on
/// the first value, so the many empty slots of a quiet series cost a
/// pointer each. One significant digit keeps a histogram at about half a
/// kilobyte with values within about 6 % of the truth, plenty for p50/p99.
#[derive(Debug, Default)]
pub struct Distribution {
    hist: Option<Box<Histogram<u16>>>,
    sum: f64,
}

impl Distribution {
    /// Adds one value; values below 1 count as 1.
    pub fn record(&mut self, value: f64) {
        if !value.is_finite() || value < 0.0 {
            return;
        }
        self.sum += value;
        let clamped = (value.round() as u64).clamp(1, HIGHEST);
        self.histogram().saturating_record(clamped);
    }

    /// Number of values.
    pub fn count(&self) -> u64 {
        self.hist.as_ref().map_or(0, |h| h.len())
    }

    /// Exact sum of the values, such as total busy time.
    pub fn sum(&self) -> f64 {
        self.sum
    }

    /// The value at quantile `q` (0-1), `None` when empty.
    pub fn quantile(&self, q: f64) -> Option<f64> {
        let hist = self.hist.as_ref().filter(|h| !h.is_empty())?;
        Some(hist.value_at_quantile(q) as f64)
    }

    fn histogram(&mut self) -> &mut Histogram<u16> {
        self.hist.get_or_insert_with(|| {
            Box::new(
                Histogram::new_with_bounds(1, HIGHEST, 1)
                    .expect("constant histogram bounds are valid"),
            )
        })
    }
}

impl Slot for Distribution {
    fn merge(&mut self, other: &Self) {
        let Some(source) = other.hist.as_ref().filter(|h| !h.is_empty()) else {
            return;
        };
        self.sum += other.sum;
        let target = self.histogram();
        // Saturating rather than `add`, which fails as a whole on overflow.
        for value in source.iter_recorded() {
            let count = value.count_at_value();
            target.saturating_record_n(value.value_iterated_to(), count);
        }
    }
}

impl Clone for Distribution {
    fn clone(&self) -> Self {
        let mut copy = Self::default();
        copy.merge(self);
        copy
    }
}

#[cfg(test)]
mod tests {
    use super::Distribution;
    use crate::domain::ring::Slot;

    #[test]
    fn percentiles_stay_within_the_histogram_precision() {
        let mut fast = Distribution::default();
        let mut slow = Distribution::default();
        for ms in 1..=90 {
            fast.record(f64::from(ms) * 10.0);
        }
        for _ in 0..10 {
            slow.record(5_000.0);
        }
        fast.merge(&slow);
        assert_eq!(fast.count(), 100);
        let p50 = fast.quantile(0.5).unwrap();
        assert!((480.0..=540.0).contains(&p50), "p50 {p50}");
        let p99 = fast.quantile(0.99).unwrap();
        assert!((4_700.0..=5_300.0).contains(&p99), "p99 {p99}");
        assert_eq!(fast.sum(), 40_950.0 + 50_000.0);
        assert!(Distribution::default().quantile(0.5).is_none());
    }
}
