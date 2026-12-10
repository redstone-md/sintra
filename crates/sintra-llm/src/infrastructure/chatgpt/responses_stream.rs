//! Events of a streamed Codex backend `POST /responses`.

use crate::domain::error::ProviderError;
use crate::infrastructure::openai::count;
use crate::infrastructure::stream::{Flow, StreamState};
use crate::infrastructure::wire::stream_error;
use serde_json::Value;

/// Applies one event to the state. Text arrives as deltas; a function call is
/// taken whole from its `output_item.done`, as the Codex CLI does. Reasoning
/// items are skipped: with `store: false` they cannot be referenced later.
pub(crate) fn apply(state: &mut StreamState<'_>, data: &str) -> Result<Flow, ProviderError> {
    let data = data.trim();
    if data.is_empty() {
        return Ok(Flow::Continue);
    }
    let event: Value = serde_json::from_str(data)
        .map_err(|e| ProviderError::Unavailable(format!("invalid stream event: {e}")))?;
    let text = |value: &Value, pointer: &str| {
        value
            .pointer(pointer)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    match event
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default()
    {
        "response.created" | "response.in_progress" => read_model(state, &event),
        "response.output_text.delta" => state.push_text(&text(&event, "/delta")),
        "response.output_item.done" => {
            let item = &event["item"];
            if item["type"] == "function_call" {
                state.push_call(
                    event["output_index"].as_u64().unwrap_or(0),
                    &text(item, "/call_id"),
                    &text(item, "/name"),
                    &text(item, "/arguments"),
                );
            }
        }
        "response.completed" | "response.incomplete" => {
            read_model(state, &event);
            if let Some(usage) = event.pointer("/response/usage").filter(|u| u.is_object()) {
                state.input_tokens = Some(count(usage, "input_tokens"));
                state.output_tokens = Some(count(usage, "output_tokens"));
            }
            state.finished = true;
            return Ok(Flow::Done);
        }
        "response.failed" => {
            let error = event.pointer("/response/error").unwrap_or(&Value::Null);
            return Err(stream_error(&error.to_string()));
        }
        "error" => return Err(stream_error(&event.to_string())),
        _ => {}
    }
    Ok(Flow::Continue)
}

fn read_model(state: &mut StreamState<'_>, event: &Value) {
    if let Some(model) = event.pointer("/response/model").and_then(Value::as_str) {
        state.model = Some(model.to_owned());
    }
}

#[cfg(test)]
mod tests {
    use super::apply;
    use crate::domain::error::ProviderError;
    use crate::infrastructure::stream::{Flow, StreamState};
    use serde_json::json;
    use std::sync::Mutex;

    #[test]
    fn text_deltas_and_a_function_call_become_a_completion() {
        let deltas = Mutex::new(Vec::new());
        let on_delta = |text: &str| deltas.lock().unwrap().push(text.to_owned());
        let mut state = StreamState::new(&on_delta);
        let events = [
            json!({"type": "response.created", "response": {"model": "gpt-5.5"}}),
            json!({"type": "response.output_item.added", "output_index": 0,
                   "item": {"type": "reasoning", "summary": []}}),
            json!({"type": "response.output_text.delta", "output_index": 1, "delta": "One "}),
            json!({"type": "response.output_text.delta", "output_index": 1, "delta": "moment."}),
            json!({"type": "response.function_call_arguments.delta", "delta": "{\"tz\""}),
            json!({"type": "response.output_item.done", "output_index": 2, "item": {
                "type": "function_call", "call_id": "call_9", "name": "time__now",
                "arguments": "{\"tz\":\"UTC\"}"}}),
        ];
        for event in events {
            assert_eq!(
                apply(&mut state, &event.to_string()).unwrap(),
                Flow::Continue
            );
        }
        let done = json!({"type": "response.completed", "response": {
            "model": "gpt-5.5", "usage": {"input_tokens": 12, "output_tokens": 7}}});
        assert_eq!(apply(&mut state, &done.to_string()).unwrap(), Flow::Done);

        let reply = state.finish(true).unwrap();
        assert_eq!(reply.text, "One moment.");
        assert_eq!(*deltas.lock().unwrap(), ["One ", "moment."]);
        assert_eq!(reply.tool_calls.len(), 1);
        assert_eq!(reply.tool_calls[0].id, "call_9");
        assert_eq!(reply.tool_calls[0].name, "time.now");
        assert_eq!(reply.tool_calls[0].arguments, json!({"tz": "UTC"}));
        assert_eq!(reply.model.as_deref(), Some("gpt-5.5"));
        assert_eq!(reply.usage.unwrap().output_tokens, 7);
    }

    #[test]
    fn a_failed_response_is_classified() {
        let on_delta = |_: &str| {};
        let mut state = StreamState::new(&on_delta);
        let failed = json!({"type": "response.failed", "response": {"error": {
            "code": "rate_limit_exceeded", "message": "Rate limit reached"}}});
        assert_eq!(
            apply(&mut state, &failed.to_string()),
            Err(ProviderError::RateLimited)
        );
    }
}
