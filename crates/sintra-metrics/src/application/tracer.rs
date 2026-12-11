//! Traces of turns. The host starts one per turn and runs the turn inside
//! its scope, so the LLM chain, the tool runner and the voice room find it
//! with [`Trace::current`] without it being passed through every call.
//! When the last handle is dropped the trace is finished: its waterfall
//! goes to the live feed and its stage times to the histograms.

use crate::application::clock::{millis, now_ms, wall_ms};
use crate::application::hub::emit;
use crate::application::path::critical_path;
use crate::domain::activity::{Activity, Phase};
use crate::domain::trace::{Span, Stage, TurnTrace};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

static NEXT_TURN: AtomicU64 = AtomicU64::new(1);

tokio::task_local! {
    static CURRENT: Trace;
}

/// A stage as recorded, in monotonic time.
#[derive(Debug, Clone)]
pub(crate) struct RawSpan {
    pub stage: Stage,
    pub label: Option<String>,
    pub start: Instant,
    /// `None` while open; an open span ends when the trace finishes.
    pub end: Option<Instant>,
    pub mark: Option<Instant>,
}

struct Inner {
    turn: u64,
    channel: String,
    voice: bool,
    created: Instant,
    spans: Mutex<Vec<RawSpan>>,
}

/// A turn's trace; clones share it.
#[derive(Clone)]
pub struct Trace(Arc<Inner>);

impl Trace {
    /// Starts the trace of a turn on `channel`.
    pub fn begin(channel: impl Into<String>, voice: bool) -> Self {
        Self(Arc::new(Inner {
            turn: NEXT_TURN.fetch_add(1, Ordering::Relaxed),
            channel: channel.into(),
            voice,
            created: Instant::now(),
            spans: Mutex::default(),
        }))
    }

    /// The trace of the turn the calling task runs, if any.
    pub fn current() -> Option<Self> {
        CURRENT.try_with(Clone::clone).ok()
    }

    /// Runs `future` with this trace as [`current`](Self::current).
    pub async fn scope<F: Future>(self, future: F) -> F::Output {
        CURRENT.scope(self, future).await
    }

    /// The turn id.
    pub fn turn(&self) -> u64 {
        self.0.turn
    }

    /// Starts a stage that ends when the guard is dropped.
    pub fn span(&self, stage: Stage, label: Option<String>) -> SpanGuard {
        self.announce(stage, &label, Phase::Start, None);
        SpanGuard {
            trace: self.clone(),
            raw: Some(RawSpan {
                stage,
                label,
                start: Instant::now(),
                end: None,
                mark: None,
            }),
        }
    }

    /// Records a stage that already ended.
    pub fn record(&self, stage: Stage, label: Option<String>, start: Instant, end: Instant) {
        let ms = millis(end.saturating_duration_since(start));
        self.announce(stage, &label, Phase::End, Some(ms));
        self.push(RawSpan {
            stage,
            label,
            start,
            end: Some(end),
            mark: None,
        });
    }

    /// Starts a stage that lasts until the trace finishes, such as playback.
    pub fn open(&self, stage: Stage) {
        self.announce(stage, &None, Phase::Start, None);
        self.push(RawSpan {
            stage,
            label: None,
            start: Instant::now(),
            end: None,
            mark: None,
        });
    }

    fn push(&self, span: RawSpan) {
        self.0
            .spans
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(span);
    }

    fn announce(&self, stage: Stage, label: &Option<String>, phase: Phase, ms: Option<u64>) {
        emit(Activity::Stage {
            turn: self.0.turn,
            channel: self.0.channel.clone(),
            voice: self.0.voice,
            stage,
            label: label.clone(),
            phase,
            ms,
        });
    }
}

/// An open stage; dropping it ends the stage.
pub struct SpanGuard {
    trace: Trace,
    raw: Option<RawSpan>,
}

impl SpanGuard {
    /// Marks a point inside the stage, such as the first token; only the
    /// first mark counts.
    pub fn mark(&mut self) {
        if let Some(raw) = self.raw.as_mut() {
            raw.mark.get_or_insert_with(Instant::now);
        }
    }
}

impl Drop for SpanGuard {
    fn drop(&mut self) {
        if let Some(mut raw) = self.raw.take() {
            let end = Instant::now();
            raw.end = Some(end);
            let ms = millis(end.saturating_duration_since(raw.start));
            self.trace
                .announce(raw.stage, &raw.label, Phase::End, Some(ms));
            self.trace.push(raw);
        }
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        let now = Instant::now();
        let mut spans =
            std::mem::take(self.spans.get_mut().unwrap_or_else(PoisonError::into_inner));
        spans.sort_by_key(|s| s.start);
        let origin = spans
            .iter()
            .map(|s| s.start)
            .min()
            .map_or(self.created, |first| first.min(self.created));
        let offset = |at: Instant| millis(at.saturating_duration_since(origin));
        let views: Vec<Span> = spans
            .iter()
            .map(|s| {
                let end = s.end.unwrap_or(now);
                Span {
                    stage: s.stage,
                    label: s.label.clone(),
                    start_ms: offset(s.start),
                    ms: millis(end.saturating_duration_since(s.start)),
                    mark_ms: s.mark.map(|m| millis(m.saturating_duration_since(s.start))),
                }
            })
            .collect();
        let total_ms = views.iter().map(|s| s.start_ms + s.ms).max().unwrap_or(0);
        let trace = TurnTrace {
            turn: self.turn,
            channel: self.channel.clone(),
            voice: self.voice,
            started_ms: if views.is_empty() {
                now_ms()
            } else {
                wall_ms(origin)
            },
            total_ms,
            spans: views,
        };
        record_histograms(&trace);
        emit(Activity::Turn { trace });
    }
}

/// Stage times of a finished turn, for the latency charts.
fn record_histograms(trace: &TurnTrace) {
    let voice = if trace.voice { "true" } else { "false" };
    metrics::histogram!("turn.total_ms", "channel" => trace.channel.clone())
        .record(trace.total_ms as f64);
    for span in &trace.spans {
        let stage = stage_name(span.stage);
        metrics::histogram!("turn.stage_ms", "stage" => stage, "voice" => voice)
            .record(span.ms as f64);
    }
    let Some(first_audio) = trace.first_audio_ms() else {
        return;
    };
    metrics::histogram!("voice.first_audio_ms").record(first_audio as f64);
    for (stage, ms) in critical_path(&trace.spans, first_audio) {
        metrics::histogram!("voice.path_ms", "stage" => stage).record(ms as f64);
    }
}

/// The label value of a stage.
pub fn stage_name(stage: Stage) -> &'static str {
    match stage {
        Stage::Endpoint => "endpoint",
        Stage::Stt => "stt",
        Stage::Queue => "queue",
        Stage::Context => "context",
        Stage::Llm => "llm",
        Stage::Tool => "tool",
        Stage::Synthesis => "synthesis",
        Stage::Playback => "playback",
        Stage::Turn => "turn",
    }
}
