//! The engine's metrics: recorded through the `metrics` facade into an
//! exporter, and drained by the core's `Stats` request, so the core shows
//! where the engine's time goes (listening, finals, synthesis per voice).

use sintra_metrics::{ExportRecorder, Exporter};
use sintra_speech_protocol::StatSample;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

static EXPORTER: OnceLock<Arc<Exporter>> = OnceLock::new();

/// Installs the exporter as the process's recorder; later calls do nothing.
pub fn install() {
    let exporter = EXPORTER.get_or_init(Exporter::new);
    if ExportRecorder(exporter.clone()).install().is_err() {
        tracing::debug!("a metrics recorder was already installed");
    }
}

/// Everything recorded since the previous call.
pub fn drain() -> Vec<StatSample> {
    let Some(exporter) = EXPORTER.get() else {
        return Vec::new();
    };
    exporter
        .drain()
        .into_iter()
        .map(|item| StatSample {
            name: item.key.name,
            labels: item.key.labels.into_iter().collect(),
            histogram: item.histogram,
            values: item.values,
        })
        .collect()
}

/// Adds busy time of a stage: the share of a core the engine spends on it.
pub fn busy(stage: &'static str, spent: Duration) {
    metrics::counter!("speech.busy_us", "stage" => stage).increment(spent.as_micros() as u64);
}

/// Records how long a final took from the end of the turn, by which pass
/// gave it: `local` (streaming model), `second` (offline model on the Pi)
/// or `cloud` (the final recognizer).
pub fn final_ms(pass: &'static str, spent: Duration) {
    metrics::histogram!("speech.final_ms", "pass" => pass).record(spent.as_secs_f64() * 1000.0);
}

/// Times one synthesis request: first audio, total time and real-time factor.
pub struct SynthesisMeter {
    started: Instant,
    first_us: AtomicU64,
    samples: AtomicU64,
}

impl SynthesisMeter {
    /// Starts timing now.
    pub fn start() -> Arc<Self> {
        Arc::new(Self {
            started: Instant::now(),
            first_us: AtomicU64::new(0),
            samples: AtomicU64::new(0),
        })
    }

    /// A chunk of `samples` was produced.
    pub fn chunk(&self, samples: usize) {
        let since = self.started.elapsed().as_micros().max(1) as u64;
        let _ = self
            .first_us
            .compare_exchange(0, since, Ordering::Relaxed, Ordering::Relaxed);
        self.samples.fetch_add(samples as u64, Ordering::Relaxed);
    }

    /// Records the request for `voice` at `sample_rate`.
    pub fn finish(&self, voice: &'static str, sample_rate: u32) {
        let spent = self.started.elapsed();
        busy("tts", spent);
        let first = self.first_us.load(Ordering::Relaxed);
        if first > 0 {
            metrics::histogram!("speech.tts_first_ms", "voice" => voice)
                .record(first as f64 / 1000.0);
        }
        metrics::histogram!("speech.tts_ms", "voice" => voice).record(spent.as_secs_f64() * 1000.0);
        let samples = self.samples.load(Ordering::Relaxed);
        if samples > 0 && sample_rate > 0 {
            let audio = samples as f64 / f64::from(sample_rate);
            // Per mille, so the histogram's integer buckets keep the precision.
            let rtf = spent.as_secs_f64() / audio * 1000.0;
            metrics::histogram!("speech.tts_rtf_permille", "voice" => voice).record(rtf);
        }
    }
}
