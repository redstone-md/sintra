//! Metrics the speech process recorded, sent to the core on request.

use serde::{Deserialize, Serialize};

/// One series' values since the previous [`Stats`](crate::SpeechToCore::Stats).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatSample {
    /// Metric name, such as `speech.tts_ms`.
    pub name: String,
    /// Labels as name and value, such as `("voice", "piper-ru-irina")`.
    pub labels: Vec<(String, String)>,
    /// True for histogram values; false for one counter increment.
    pub histogram: bool,
    /// The values.
    pub values: Vec<f64>,
}
