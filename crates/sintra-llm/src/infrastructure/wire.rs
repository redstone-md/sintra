//! Details shared by both wire formats.

use crate::domain::error::ProviderError;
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
    let lower = body.to_lowercase();
    if names_billing(&lower) || status.as_u16() == 402 {
        return ProviderError::Billing(detail);
    }
    match status.as_u16() {
        429 => ProviderError::RateLimited,
        401..=404 => ProviderError::Misconfigured(detail),
        400 | 413 | 422 => classify_request_error(&lower, detail),
        _ => ProviderError::Unavailable(detail),
    }
}

/// Classifies an error a provider reports inside a stream that started fine.
pub(crate) fn stream_error(message: &str) -> ProviderError {
    let lower = message.to_lowercase();
    let detail = format!("stream: {}", error_message(message));
    if names_context_overflow(&lower) {
        ProviderError::ContextOverflow(detail)
    } else if lower.contains("rate limit") || lower.contains("rate_limit") {
        ProviderError::RateLimited
    } else {
        ProviderError::Unavailable(detail)
    }
}

/// OpenAI reports an exhausted paid quota as 429 `insufficient_quota`, and
/// Anthropic an empty balance as 400; waiting a minute fixes neither.
fn names_billing(body: &str) -> bool {
    [
        "credit balance",
        "billing",
        "insufficient_quota",
        "insufficient balance",
    ]
    .iter()
    .any(|n| body.contains(n))
}

/// The server could not read the model's own tool-call markup: a fault of
/// that provider and model, which another may not repeat.
fn names_tool_parse_failure(body: &str) -> bool {
    [
        "tool_use_failed",
        "failed to call a function",
        "dsml",
        "tool call pars",
        "parse tool call",
        "extracting tool call",
    ]
    .iter()
    .any(|n| body.contains(n))
}

fn names_context_overflow(body: &str) -> bool {
    [
        "context_length_exceeded",
        "context length",
        "context window",
        "maximum context",
        "prompt is too long",
        "input is too long",
        "too many input tokens",
    ]
    .iter()
    .any(|n| body.contains(n))
}

/// Some providers answer 400 or 413 for problems of the account, not the
/// request: Gemini for a bad key, Groq for a per-minute token limit, or one
/// model's tool call the server could not parse (Groq's `tool_use_failed`,
/// DeepSeek's DSML markup). Those must move the chain on; only a request
/// every provider would refuse stops it.
fn classify_request_error(body: &str, detail: String) -> ProviderError {
    let has = |needles: &[&str]| needles.iter().any(|n| body.contains(n));
    if names_context_overflow(body) {
        ProviderError::ContextOverflow(detail)
    } else if has(&["api key", "api_key", "apikey", "permission"]) {
        ProviderError::Misconfigured(detail)
    } else if has(&[
        "rate limit",
        "rate_limit",
        "tokens per minute",
        "quota",
        "too large",
    ]) {
        ProviderError::RateLimited
    } else if names_tool_parse_failure(body) || has(&["model_not_found"]) {
        ProviderError::Unavailable(detail)
    } else {
        ProviderError::Rejected(detail)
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

/// Key that carries arguments a model wrote as invalid JSON (or as a non-object).
pub const INVALID_JSON: &str = "_invalid_json";

/// Parses tool arguments into an object. Providers reject anything but an
/// object when the call is sent back in history, so invalid text is wrapped
/// under [`INVALID_JSON`] for the agent to report.
pub(crate) fn parse_arguments(raw: &str) -> serde_json::Value {
    if raw.trim().is_empty() {
        return serde_json::json!({});
    }
    match serde_json::from_str::<serde_json::Value>(raw) {
        Ok(value) if value.is_object() => value,
        _ => serde_json::json!({ INVALID_JSON: raw }),
    }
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
    fn account_problems_behind_a_400_move_the_chain_on() {
        let gemini =
            r#"{"error":{"code":400,"message":"API key not valid.","status":"INVALID_ARGUMENT"}}"#;
        assert!(matches!(
            status_error(StatusCode::BAD_REQUEST, gemini),
            ProviderError::Misconfigured(_)
        ));
        let groq = r#"{"error":{"message":"Request too large: tokens per minute (TPM)"}}"#;
        assert_eq!(
            status_error(StatusCode::PAYLOAD_TOO_LARGE, groq),
            ProviderError::RateLimited
        );
        let tool = r#"{"error":{"code":"tool_use_failed","message":"Failed to call a function"}}"#;
        assert!(status_error(StatusCode::BAD_REQUEST, tool).is_retryable());
        let dsml = r#"{"error":{"message":"Failed to parse DSML tool call in model output"}}"#;
        assert!(status_error(StatusCode::BAD_REQUEST, dsml).is_retryable());
    }

    #[test]
    fn billing_and_context_overflow_get_their_own_classes() {
        let quota = r#"{"error":{"message":"You exceeded your current quota","code":"insufficient_quota"}}"#;
        assert!(matches!(
            status_error(StatusCode::TOO_MANY_REQUESTS, quota),
            ProviderError::Billing(_)
        ));
        let anthropic = r#"{"error":{"message":"Your credit balance is too low"}}"#;
        assert!(matches!(
            status_error(StatusCode::BAD_REQUEST, anthropic),
            ProviderError::Billing(_)
        ));
        let long = r#"{"error":{"message":"prompt is too long: 210000 tokens > 200000 maximum"}}"#;
        assert!(matches!(
            status_error(StatusCode::BAD_REQUEST, long),
            ProviderError::ContextOverflow(_)
        ));
    }

    #[test]
    fn invalid_tool_json_becomes_an_object() {
        assert_eq!(
            parse_arguments("{\"a\":1"),
            serde_json::json!({ INVALID_JSON: "{\"a\":1" })
        );
        assert_eq!(parse_arguments("[1]")[INVALID_JSON], "[1]");
    }

    #[test]
    fn dotted_tool_names_round_trip() {
        assert_eq!(encode_tool_name("media.play"), "media__play");
        assert_eq!(decode_tool_name("media__play"), "media.play");
    }
}
