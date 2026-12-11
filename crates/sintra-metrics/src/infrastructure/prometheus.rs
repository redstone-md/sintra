//! The Prometheus text exposition format (version 0.0.4). Histograms are
//! exposed as summaries: quantiles over the last 15 minutes, with the sum
//! and count since start.

use crate::application::registry::SummaryRow;
use crate::domain::series::Kind;
use std::collections::BTreeMap;
use std::fmt::Write;

/// The content type of the format.
pub const CONTENT_TYPE: &str = "text/plain; version=0.0.4; charset=utf-8";

/// Renders `rows`, as [`Registry::summary`](crate::Registry::summary) gives
/// them, grouped by metric.
pub fn render(rows: &[SummaryRow]) -> String {
    let mut families: BTreeMap<String, Vec<&SummaryRow>> = BTreeMap::new();
    for row in rows {
        families.entry(metric_name(row)).or_default().push(row);
    }
    let mut out = String::new();
    for (name, rows) in families {
        let kind = match rows[0].kind {
            Kind::Gauge => "gauge",
            Kind::Counter => "counter",
            Kind::Histogram => "summary",
        };
        let _ = writeln!(out, "# TYPE {name} {kind}");
        for row in rows {
            let labels = |extra: Option<(&str, &str)>| labels(&row.key.labels, extra);
            match row.kind {
                Kind::Gauge | Kind::Counter => {
                    let _ = writeln!(out, "{name}{} {}", labels(None), row.total);
                }
                Kind::Histogram => {
                    let quantiles = [
                        ("0.5", row.window.p50),
                        ("0.9", row.window.p90),
                        ("0.99", row.window.p99),
                    ];
                    for (q, value) in quantiles {
                        if let Some(value) = value {
                            let _ =
                                writeln!(out, "{name}{} {value}", labels(Some(("quantile", q))));
                        }
                    }
                    let sum = row.total_sum.unwrap_or(0.0);
                    let _ = writeln!(out, "{name}_sum{} {sum}", labels(None));
                    let _ = writeln!(out, "{name}_count{} {}", labels(None), row.total);
                }
            }
        }
    }
    out
}

fn metric_name(row: &SummaryRow) -> String {
    let base: String = row
        .key
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    match row.kind {
        Kind::Counter => format!("sintra_{base}_total"),
        _ => format!("sintra_{base}"),
    }
}

fn labels(labels: &BTreeMap<String, String>, extra: Option<(&str, &str)>) -> String {
    let pairs: Vec<String> = labels
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .chain(extra)
        .map(|(k, v)| format!("{k}=\"{}\"", escape(v)))
        .collect();
    if pairs.is_empty() {
        String::new()
    } else {
        format!("{{{}}}", pairs.join(","))
    }
}

fn escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}
