//! Chunks of a streamed `POST /chat/completions`.

use crate::domain::error::ProviderError;
use crate::infrastructure::openai::count;
use crate::infrastructure::stream::{Flow, StreamState};
use crate::infrastructure::wire::stream_error;
use serde_json::Value;

/// Applies one `data:` payload to the state.
pub(crate) fn apply(state: &mut StreamState<'_>, data: &str) -> Result<Flow, ProviderError> {
    let data = data.trim();
    if data == "[DONE]" {
        return Ok(Flow::Done);
    }
    if data.is_empty() {
        return Ok(Flow::Continue);
    }
    let chunk: Value = serde_json::from_str(data)
        .map_err(|e| ProviderError::Unavailable(format!("invalid stream chunk: {e}")))?;
    if let Some(error) = chunk.get("error") {
        return Err(stream_error(&error.to_string()));
    }
    if let Some(model) = chunk.get("model").and_then(Value::as_str) {
        state.model = Some(model.to_owned());
    }
    if let Some(usage) = chunk.get("usage").filter(|u| u.is_object()) {
        state.input_tokens = Some(count(usage, "prompt_tokens"));
        state.output_tokens = Some(count(usage, "completion_tokens"));
    }
    let Some(choice) = chunk.pointer("/choices/0") else {
        return Ok(Flow::Continue);
    };
    if choice.get("finish_reason").is_some_and(|r| !r.is_null()) {
        state.finished = true;
    }
    let Some(delta) = choice.get("delta") else {
        return Ok(Flow::Continue);
    };
    if let Some(text) = delta.get("content").and_then(Value::as_str) {
        state.push_text(text);
    }
    for call in delta
        .get("tool_calls")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let text = |pointer: &str| call.pointer(pointer).and_then(Value::as_str).unwrap_or("");
        state.push_call(
            call.get("index").and_then(Value::as_u64).unwrap_or(0),
            text("/id"),
            text("/function/name"),
            text("/function/arguments"),
        );
    }
    Ok(Flow::Continue)
}
