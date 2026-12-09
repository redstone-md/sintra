//! Details shared by both wire formats.

use crate::domain::provider::ProviderError;
use reqwest::StatusCode;

/// Tool names travel as `[a-zA-Z0-9_-]{1,64}` on both APIs, so the dots of
/// Sintra's names (`time.now`) become double underscores.
pub(crate) fn encode_tool_name(name: &str) -> String {
    name.replace('.', "__")
}

/// Reverses [`encode_tool_name`].
pub(crate) fn decode_tool_name(name: &str) -> String {
    name.replace("__", ".")
}

/// Maps an HTTP failure to the chain's error kinds. Only the provider's own
/// `error.message` (or the start of the body) is kept.
pub(crate) fn status_error(status: StatusCode, body: &str) -> ProviderError {
    let detail = format!("HTTP {}: {}", status.as_u16(), error_message(body));
    match status.as_u16() {
        429 => ProviderError::RateLimited,
        401..=404 => ProviderError::Misconfigured(detail),
        400 | 413 | 422 => ProviderError::Rejected(detail),
        _ => ProviderError::Unavailable(detail),
    }
}

fn error_message(body: &str) -> String {
    let parsed: Option<serde_json::Value> = serde_json::from_str(body).ok();
    let message = parsed
        .as_ref()
        .and_then(|v| {
            let error = v.get("error").unwrap_or(v);
            error
                .get("message")
                .and_then(|m| m.as_str())
                .or_else(|| error.as_str())
        })
        .unwrap_or(body);
    let message = message.trim();
    match message.char_indices().nth(200) {
        Some((cut, _)) => format!("{}…", &message[..cut]),
        None => message.to_owned(),
    }
}

/// Parses tool arguments; a model that writes invalid JSON gets its text back
/// as a string so the tool can report the problem.
pub(crate) fn parse_arguments(raw: &str) -> serde_json::Value {
    if raw.trim().is_empty() {
        return serde_json::json!({});
    }
    serde_json::from_str(raw).unwrap_or_else(|_| serde_json::Value::String(raw.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_map_to_chain_decisions() {
        let body = r#"{"error":{"message":"Invalid API Key","type":"auth"}}"#;
        assert_eq!(
            status_error(StatusCode::UNAUTHORIZED, body),
            ProviderError::Misconfigured("HTTP 401: Invalid API Key".into())
        );
        assert_eq!(
            status_error(StatusCode::TOO_MANY_REQUESTS, ""),
            ProviderError::RateLimited
        );
        assert!(matches!(
            status_error(StatusCode::BAD_GATEWAY, "<html>"),
            ProviderError::Unavailable(_)
        ));
        assert!(matches!(
            status_error(StatusCode::BAD_REQUEST, "{}"),
            ProviderError::Rejected(_)
        ));
    }

    #[test]
    fn dotted_tool_names_round_trip() {
        assert_eq!(encode_tool_name("media.play"), "media__play");
        assert_eq!(decode_tool_name("media__play"), "media.play");
    }
}
