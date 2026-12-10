//! Reading tool arguments. The schema was checked before the call, so these
//! only trim and reject blank values.

use serde_json::Value;
use sintra_shared::DomainError;

/// A required non-blank string argument, trimmed.
pub(crate) fn text<'a>(args: &'a Value, key: &str) -> Result<&'a str, DomainError> {
    optional_text(args, key).ok_or_else(|| DomainError::invalid(format!("{key} is required")))
}

/// An optional string argument, trimmed; blank counts as missing.
pub(crate) fn optional_text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

/// The non-blank strings of an array argument, trimmed.
pub(crate) fn texts(args: &Value, key: &str) -> Vec<String> {
    args.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect()
}

/// An optional integer argument clamped to `min..=max`.
pub(crate) fn clamped(args: &Value, key: &str, min: i64, max: i64) -> Option<i64> {
    args.get(key)
        .and_then(Value::as_i64)
        .map(|value| value.clamp(min, max))
}

/// Cuts `text` to `max_chars` characters, ending with an ellipsis when cut.
pub(crate) fn shorten(text: &str, max_chars: usize) -> String {
    match text.char_indices().nth(max_chars) {
        Some((cut, _)) => format!("{}…", text[..cut].trim_end()),
        None => text.to_owned(),
    }
}
