//! `POST /chat/completions`, as served by NIM, Groq, Gemini, OpenRouter, Ollama
//! and the rest.

use crate::domain::error::ProviderError;
use crate::domain::message::{Message, Role, ToolCall};
use crate::domain::provider::{CompletionRequest, Usage};
use crate::infrastructure::http::Reply;
use crate::infrastructure::wire::{decode_tool_name, encode_tool_name, parse_arguments};
use serde_json::{Value, json};

/// Request body. `prompt_cache_key` goes only to endpoints known to accept
/// it, because strict OpenAI-compatible servers reject unknown fields.
pub(crate) fn body(model: &str, request: &CompletionRequest, prompt_cache_key: bool) -> Value {
    let messages: Vec<Value> = request.messages.iter().map(message).collect();
    let mut body = json!({ "model": model, "messages": messages });
    if let Some(key) = request.cache_key.as_ref().filter(|_| prompt_cache_key) {
        body["prompt_cache_key"] = json!(key);
    }
    if !request.tools.is_empty() {
        let tools: Vec<Value> = request
            .tools
            .iter()
            .map(|tool| {
                json!({
                    "type": "function",
                    "function": {
                        "name": encode_tool_name(&tool.name),
                        "description": tool.description,
                        "parameters": tool.parameters,
                    }
                })
            })
            .collect();
        body["tools"] = Value::Array(tools);
        if request.forbid_tool_calls {
            body["tool_choice"] = json!("none");
        }
    }
    if request.max_tokens > 0 {
        body["max_tokens"] = json!(request.max_tokens);
    }
    body
}

fn message(message: &Message) -> Value {
    let role = match message.role {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::Tool => "tool",
    };
    let mut value = json!({ "role": role, "content": message.content });
    if !message.tool_calls.is_empty() {
        let calls: Vec<Value> = message
            .tool_calls
            .iter()
            .map(|call| {
                json!({
                    "id": call.id,
                    "type": "function",
                    "function": {
                        "name": encode_tool_name(&call.name),
                        "arguments": call.arguments.to_string(),
                    }
                })
            })
            .collect();
        value["tool_calls"] = Value::Array(calls);
        if message.content.is_empty() {
            value["content"] = Value::Null;
        }
    }
    if let Some(id) = &message.tool_call_id {
        value["tool_call_id"] = json!(id);
    }
    value
}

/// Response body.
pub(crate) fn parse(body: &Value) -> Result<Reply, ProviderError> {
    let message = body
        .pointer("/choices/0/message")
        .ok_or_else(|| ProviderError::Unavailable("response has no choices".into()))?;
    let text = message
        .get("content")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let tool_calls = message
        .get("tool_calls")
        .and_then(Value::as_array)
        .map(|calls| calls.iter().filter_map(tool_call).collect())
        .unwrap_or_default();
    let usage = body.get("usage").map(|u| Usage {
        input_tokens: count(u, "prompt_tokens"),
        output_tokens: count(u, "completion_tokens"),
    });
    Ok(Reply {
        text,
        tool_calls,
        model: body.get("model").and_then(Value::as_str).map(str::to_owned),
        usage,
    })
}

fn tool_call(call: &Value) -> Option<ToolCall> {
    let function = call.get("function")?;
    Some(ToolCall {
        id: call
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        name: decode_tool_name(function.get("name")?.as_str()?),
        arguments: parse_arguments(
            function
                .get("arguments")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        ),
    })
}

pub(crate) fn count(usage: &Value, field: &str) -> u32 {
    usage
        .get(field)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::message::ToolSpec;

    #[test]
    fn tool_turns_round_trip_through_the_wire_format() {
        let call = ToolCall {
            id: "c1".into(),
            name: "time.now".into(),
            arguments: json!({}),
        };
        let request = CompletionRequest {
            messages: vec![
                Message::text(Role::User, "time?"),
                Message {
                    tool_calls: vec![call],
                    ..Message::text(Role::Assistant, "")
                },
                Message {
                    tool_call_id: Some("c1".into()),
                    ..Message::text(Role::Tool, "14:05")
                },
            ],
            tools: vec![ToolSpec {
                name: "time.now".into(),
                description: "Current time".into(),
                parameters: json!({"type": "object"}),
            }],
            cache_key: Some("sintra".into()),
            ..CompletionRequest::default()
        };
        assert!(body("m", &request, false).get("prompt_cache_key").is_none());
        let body = body("m", &request, true);
        assert_eq!(body["prompt_cache_key"], "sintra");
        assert_eq!(body["tools"][0]["function"]["name"], "time__now");
        assert_eq!(body["messages"][1]["content"], Value::Null);
        assert_eq!(body["messages"][2]["tool_call_id"], "c1");
        assert!(body.get("max_tokens").is_none());

        let response = json!({
            "model": "m-2",
            "choices": [{"message": {"content": null, "tool_calls": [
                {"id": "c2", "type": "function",
                 "function": {"name": "time__now", "arguments": "{\"tz\":\"UTC\"}"}}]}}],
            "usage": {"prompt_tokens": 10, "completion_tokens": 3}
        });
        let reply = parse(&response).unwrap();
        assert_eq!(reply.tool_calls[0].name, "time.now");
        assert_eq!(reply.tool_calls[0].arguments, json!({"tz": "UTC"}));
        assert_eq!(reply.usage.unwrap().output_tokens, 3);
    }
}
