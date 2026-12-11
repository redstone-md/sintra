//! The speech engine's own metrics (stage timings, busy time), fetched
//! with `Stats` and recorded under the names the engine used.

use sintra_speech_protocol::StatSample;
use std::time::Duration;

/// How often the engine is asked for its metrics.
pub(super) const STATS_EVERY: Duration = Duration::from_secs(2);

/// Records the engine's samples through the `metrics` facade.
pub(super) fn absorb(samples: Vec<StatSample>) {
    for sample in samples {
        let labels: Vec<metrics::Label> = sample
            .labels
            .into_iter()
            .map(|(k, v)| metrics::Label::new(k, v))
            .collect();
        if sample.histogram {
            let histogram = metrics::histogram!(sample.name, labels);
            for value in sample.values {
                histogram.record(value);
            }
        } else {
            let total: f64 = sample.values.iter().sum();
            metrics::counter!(sample.name, labels).increment(total.max(0.0) as u64);
        }
    }
}
