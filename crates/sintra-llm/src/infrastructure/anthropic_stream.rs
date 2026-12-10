//! Events of a streamed Anthropic `POST /messages`.

use crate::domain::error::ProviderError;
use crate::infrastructure::openai::count;
use crate::infrastructure::stream::{Flow, StreamState};
use crate::infrastructure::wire::stream_error;
use serde_json::Value;

/// Applies one event to the state.
pub(crate) fn apply(
    state: &mut StreamState<'_>,
    event: &str,
    data: &str,
) -> Result<Flow, ProviderError> {
    if event == "ping" || data.trim().is_empty() {
        return Ok(Flow::Continue);
    }
    let payload: Value = serde_json::from_str(data)
        .map_err(|e| ProviderError::Unavailable(format!("invalid stream event: {e}")))?;
    let index = payload.get("index").and_then(Value::as_u64).unwrap_or(0);
    match payload.get("type").and_then(Value::as_str).unwrap_or(event) {
        "message_start" => {
            let message = &payload["message"];
            state.model = message["model"].as_str().map(str::to_owned);
            if let Some(usage) = message.get("usage") {
                state.input_tokens = Some(count(usage, "input_tokens"));
            }
        }
        "content_block_start" => {
            let block = &payload["content_block"];
            match block["type"].as_str() {
                Some("text") => state.push_text(block["text"].as_str().unwrap_or("")),
                Some("tool_use") => state.push_call(
                    index,
                    block["id"].as_str().unwrap_or(""),
                    block["name"].as_str().unwrap_or(""),
                    "",
                ),
                _ => {}
            }
        }
        "content_block_delta" => {
            let delta = &payload["delta"];
            match delta["type"].as_str() {
                Some("text_delta") => state.push_text(delta["text"].as_str().unwrap_or("")),
                Some("input_json_delta") => {
                    state.push_call(index, "", "", delta["partial_json"].as_str().unwrap_or(""));
                }
                _ => {}
            }
        }
        "message_delta" => {
            if let Some(usage) = payload.get("usage") {
                state.output_tokens = Some(count(usage, "output_tokens"));
            }
            if payload
                .pointer("/delta/stop_reason")
                .is_some_and(|r| !r.is_null())
            {
                state.finished = true;
            }
        }
        "message_stop" => return Ok(Flow::Done),
        "error" => return Err(stream_error(&payload["error"].to_string())),
        _ => {}
    }
    Ok(Flow::Continue)
}
