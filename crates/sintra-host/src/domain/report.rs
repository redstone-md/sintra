//! Facts the `/context`, `/model` and `/status` replies show.

use std::fmt;
use std::time::Duration;

/// A provider as people name it: `name (model)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelLabel {
    /// Provider name from `[[llm.providers]]`.
    pub name: String,
    /// Model id at that provider; may be empty.
    pub model: String,
}

impl fmt::Display for ModelLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.model.is_empty() {
            f.write_str(&self.name)
        } else {
            write!(f, "{} ({})", self.name, self.model)
        }
    }
}

/// What `/context` reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextReport {
    /// Stored messages, the summary note included.
    pub messages: usize,
    /// Estimated tokens of those messages.
    pub tokens: usize,
    /// Whether older messages were folded into a summary note.
    pub summary: bool,
    /// The provider the next turn tries first; `None` without providers.
    pub model: Option<ModelLabel>,
}

/// What `/status` reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusReport {
    /// Version of the running binary.
    pub version: &'static str,
    /// Time since start.
    pub uptime: Duration,
    /// The provider the next turn tries first; `None` without providers.
    pub model: Option<ModelLabel>,
    /// Configured providers.
    pub providers: usize,
    /// Providers not cooling down after a failure.
    pub ready: usize,
    /// Whether a turn of this conversation runs now.
    pub busy: bool,
}

/// `/model` without an argument: the current provider and the choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelChoice {
    /// The provider the next turn tries first; `None` without providers.
    pub current: Option<ModelLabel>,
    /// Every configured provider, in configuration order.
    pub available: Vec<ModelLabel>,
}

/// Uptime as days, hours and minutes, in the reply's units.
pub(crate) fn duration(uptime: Duration, units: [&str; 3]) -> String {
    let minutes = uptime.as_secs() / 60;
    let (days, hours, minutes) = (minutes / 1440, minutes / 60 % 24, minutes % 60);
    let [d, h, m] = units;
    match (days, hours) {
        (0, 0) => format!("{minutes} {m}"),
        (0, _) => format!("{hours} {h} {minutes} {m}"),
        _ => format!("{days} {d} {hours} {h}"),
    }
}

/// Labels joined for one line.
pub(crate) fn list(labels: &[ModelLabel]) -> String {
    labels
        .iter()
        .map(ModelLabel::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}
