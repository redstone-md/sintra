//! Tool arguments read into watch requests, and watches as the model sees them.

use crate::builtin::common::args;
use serde_json::{Value, json};
use sintra_scheduler::domain::when::duration_seconds;
use sintra_scheduler::{Extract, Source, Watch, WatchError, WatchPlan};
use std::time::Duration;

/// The plan of `watch.create`; `tab` is the browser tab to read and its
/// address, when the watch follows an open tab instead of fetching.
pub(super) fn plan(args: &Value, tab: Option<(&str, &str)>) -> Result<WatchPlan, WatchError> {
    let required = |key: &str| {
        args::optional_text(args, key)
            .ok_or_else(|| WatchError::Invalid(format!("{key} is required")))
    };
    let extract = Extract::from_parts(
        args::optional_text(args, "json_pointer"),
        args::optional_text(args, "selector"),
        args.get("regex")
            .and_then(Value::as_str)
            .filter(|r| !r.is_empty()),
    )?;
    let headers = args
        .get("headers")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(name, value)| Some((name.clone(), value.as_str()?.to_owned())));
    Ok(WatchPlan {
        label: required("label")?.to_owned(),
        source: match tab {
            Some((tab, url)) => Source::new(url, headers, extract)?.in_tab(tab),
            None => Source::new(required("url")?, headers, extract)?,
        },
        instruction: required("instruction")?.to_owned(),
        interval: duration(args, "interval")?,
        lifetime: duration(args, "lifetime")?,
    })
}

fn duration(args: &Value, key: &str) -> Result<Option<Duration>, WatchError> {
    args::optional_text(args, key)
        .map(|text| {
            duration_seconds(text)
                .map(Duration::from_secs)
                .map_err(|e| WatchError::Invalid(format!("{key}: {e}")))
        })
        .transpose()
}

/// A watch as the model sees it: never its header values.
pub(super) fn watch_json(watch: &Watch) -> Value {
    let value = watch.value.as_ref().map(|v| v.shown()).unwrap_or_default();
    json!({
        "id": watch.id.0,
        "label": watch.label,
        "url": watch.source.shown_url(),
        "tab": watch.source.tab,
        "headers": watch.source.headers.keys().collect::<Vec<_>>(),
        "every_seconds": watch.interval_seconds,
        "expires_at": watch.expires_at.to_string(),
        "current_value": if value.is_empty() { "(nothing matched yet)".to_owned() } else { value },
        "changes": watch.changes,
        "state": watch.state,
    })
}
