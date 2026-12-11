//! Metrics of Sintra.
//!
//! Every crate records through the [`metrics`] facade (`counter!`,
//! `gauge!`, `histogram!`). In the core, [`RegistryRecorder`] keeps each
//! series in fixed rings: one-second slots for 15 minutes and one-minute
//! slots for the retention, latencies as histograms in 10-second, one-minute
//! and 10-minute slots. Memory stays bounded whatever the uptime. The speech
//! engine records into an [`Exporter`] instead, which the core drains over
//! the speech socket.
//!
//! Turns are traced with [`Trace`]; their stages and finished waterfalls,
//! voice rooms and fallbacks go to the live feed of the [`Hub`]. Nothing
//! here records what people say or the replies.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::clock::{now_ms, now_secs};
pub use application::export::{ExportRecorder, Exported, Exporter};
pub use application::hub::{Feed, Hub, emit};
pub use application::in_flight::InFlight;
pub use application::recorder::RegistryRecorder;
pub use application::registry::{Registry, SeriesView, SummaryRow};
pub use application::sampler::Sampler;
pub use application::tracer::{SpanGuard, Trace, stage_name};
pub use domain::activity::{Activity, LiveRoom, LiveSnapshot, LiveTurn, Phase};
pub use domain::key::SeriesKey;
pub use domain::series::{Kind, Point};
pub use domain::trace::{Span, Stage, TurnTrace};
pub use domain::window::Window;
pub use infrastructure::process::ProcessLoad;
pub use infrastructure::prometheus;
pub use metrics;

/// Runs `body` timed and records its milliseconds in the histogram `name`
/// with `labels`; for hook points that only need a latency.
#[macro_export]
macro_rules! timed {
    ($name:expr $(, $k:expr => $v:expr)* ; $body:expr) => {{
        let started = ::std::time::Instant::now();
        let out = $body;
        $crate::metrics::histogram!($name $(, $k => $v)*)
            .record(started.elapsed().as_secs_f64() * 1000.0);
        out
    }};
}
