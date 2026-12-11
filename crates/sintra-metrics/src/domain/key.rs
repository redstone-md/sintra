//! The identity of one time series: a metric name and its labels.

use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt;

/// A metric name with labels kept sorted, so two recordings with the same
/// labels in another order land in the same series.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct SeriesKey {
    /// Dotted name, such as `llm.first_token_ms`.
    pub name: String,
    /// Label values by label name.
    pub labels: BTreeMap<String, String>,
}

impl SeriesKey {
    /// A key without labels.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            labels: BTreeMap::new(),
        }
    }

    /// The same key with one more label.
    pub fn with(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.labels.insert(label.into(), value.into());
        self
    }

    /// The key a `metrics` macro call recorded with.
    pub fn from_metrics(key: &metrics::Key) -> Self {
        Self {
            name: key.name().to_owned(),
            labels: key
                .labels()
                .map(|l| (l.key().to_owned(), l.value().to_owned()))
                .collect(),
        }
    }

    /// Whether a query for `names` includes this series. An entry ending in
    /// `.` selects a whole family, such as `process.`; an empty list selects
    /// everything.
    pub fn selected_by(&self, names: &[String]) -> bool {
        names.is_empty()
            || names.iter().any(|n| {
                if n.ends_with('.') {
                    self.name.starts_with(n.as_str())
                } else {
                    self.name == *n
                }
            })
    }
}

impl fmt::Display for SeriesKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)?;
        if self.labels.is_empty() {
            return Ok(());
        }
        let labels: Vec<String> = self
            .labels
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        write!(f, "{{{}}}", labels.join(","))
    }
}
