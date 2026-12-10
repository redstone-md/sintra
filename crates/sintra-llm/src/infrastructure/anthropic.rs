//! `POST /messages` of the Anthropic API.

use crate::domain::error::ProviderError;
use crate::domain::message::{Message, Role, ToolCall};
use crate::domain::provider::{CompletionRequest, Usage};
use crate::infrastructure::http::Reply;
use crate::infrastructure::openai::count;
use crate::infrastructure::wire::{decode_tool_name, encode_tool_name};
use serde_json::{Value, json};

/// Stands in for an assistant turn that had no text and no tool calls.
const EMPTY_REPLY: &str = "(no reply)";

/// The API requires `max_tokens`; used when the request leaves it at 0.
const DEFAULT_MAX_TOKENS: u32 = 2048;

/// Request body. System messages become `system` blocks, the first one marked
/// for prompt caching because it is the stable prefix (the rest, such as a
/// conversation summary, change); tool results become `tool_result` blocks of
/// a user turn; consecutive turns of one role merge, because the API wants
/// them alternating.
pub(crate) fn body(model: &str, request: &CompletionRequest) -> Value {
    let system: Vec<Value> = request
        .messages
        .iter()
        .filter(|m| m.role == Role::System && !m.content.trim().is_empty())
        .enumerate()
        .map(|(position, m)| {
            let mut block = json!({ "type": "text", "text": m.content });
            if position == 0 {
                block["cache_control"] = json!({ "type": "ephemeral" });
            }
            block
        })
        .collect();
    let mut turns: Vec<(&str, Vec<Value>)> = Vec::new();
    for message in request.messages.iter().filter(|m| m.role != Role::System) {
        let (role, blocks) = blocks(message);
        match turns.last_mut() {
            Some((last, content)) if *last == role => content.extend(blocks),
            _ => turns.push((role, blocks)),
        }
    }
    let messages: Vec<Value> = turns
        .into_iter()
        .map(|(role, content)| json!({ "role": role, "content": content }))
        .collect();
    let max_tokens = match request.max_tokens {
        0 => DEFAULT_MAX_TOKENS,
        n => n,
    };
    let mut body = json!({ "model": model, "max_tokens": max_tokens, "messages": messages });
    if !system.is_empty() {
        body["system"] = Value::Array(system);
    }
    if !request.tools.is_empty() {
        let tools: Vec<Value> = request
            .tools
            .iter()
            .map(|tool| {
                json!({
                    "name": encode_tool_name(&tool.name),
                    "description": tool.description,
                    "input_schema": tool.parameters,
                })
            })
            .collect();
        body["tools"] = Value::Array(tools);
        if request.forbid_tool_calls {
            body["tool_choice"] = json!({ "type": "none" });
        }
    }
    body
}

fn blocks(message: &Message) -> (&'static str, Vec<Value>) {
    match message.role {
        Role::Tool => (
            "user",
            vec![json!({
                "type": "tool_result",
                "tool_use_id": message.tool_call_id.clone().unwrap_or_default(),
                "content": message.content,
            })],
        ),
        Role::Assistant => {
            let mut blocks = Vec::new();
            if !message.content.is_empty() {
                blocks.push(json!({ "type": "text", "text": message.content }));
            }
            blocks.extend(message.tool_calls.iter().map(|call| {
                json!({
                    "type": "tool_use",
                    "id": call.id,
                    "name": encode_tool_name(&call.name),
                    "input": call.arguments,
                })
            }));
            if blocks.is_empty() {
                // The API rejects empty content; an empty reply still needs a turn
                // so the roles keep alternating.
                blocks.push(json!({ "type": "text", "text": EMPTY_REPLY }));
            }
            ("assistant", blocks)
        }
        Role::User | Role::System => (
            "user",
            vec![json!({ "type": "text", "text": message.content })],
        ),
    }
}

/// Response body.
pub(crate) fn parse(body: &Value) -> Result<Reply, ProviderError> {
    let content = body
        .get("content")
        .and_then(Value::as_array)
        .ok_or_else(|| ProviderError::Unavailable("response has no content".into()))?;
    let mut text = String::new();
    let mut tool_calls = Vec::new();
    for block in content {
        match block.get("type").and_then(Value::as_str) {
            Some("text") => text.push_str(block["text"].as_str().unwrap_or_default()),
            Some("tool_use") => tool_calls.push(ToolCall {
                id: block["id"].as_str().unwrap_or_default().to_owned(),
                name: decode_tool_name(block["name"].as_str().unwrap_or_default()),
                arguments: block.get("input").cloned().unwrap_or_else(|| json!({})),
            }),
            _ => {}
        }
    }
    Ok(Reply {
        text,
        tool_calls,
        model: body.get("model").and_then(Value::as_str).map(str::to_owned),
        usage: body.get("usage").map(|u| Usage {
            input_tokens: count(u, "input_tokens"),
            output_tokens: count(u, "output_tokens"),
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_results_merge_into_one_user_turn_after_the_call() {
        let call = |id: &str| ToolCall {
            id: id.into(),
            name: "time.now".into(),
            arguments: json!({}),
        };
        let result = |id: &str| Message {
            tool_call_id: Some(id.into()),
            ..Message::text(Role::Tool, "ok")
        };
        let request = CompletionRequest {
            messages: vec![
                Message::text(Role::System, "Be brief."),
                Message::text(Role::User, "time?"),
                Message {
                    tool_calls: vec![call("a"), call("b")],
                    ..Message::text(Role::Assistant, "")
                },
                result("a"),
                result("b"),
            ],
            ..CompletionRequest::default()
        };
        let body = body("claude", &request);
        assert_eq!(body["system"][0]["text"], "Be brief.");
        assert_eq!(body["system"][0]["cache_control"]["type"], "ephemeral");
        assert_eq!(body["max_tokens"], DEFAULT_MAX_TOKENS);
        let messages = body["messages"].as_array().unwrap();
        assert_eq!(messages.len(), 3);
        assert_eq!(messages[1]["content"][1]["name"], "time__now");
        assert_eq!(messages[2]["content"].as_array().unwrap().len(), 2);

        let reply = parse(&json!({
            "model": "claude",
            "content": [{"type": "text", "text": "Hi"},
                        {"type": "tool_use", "id": "t", "name": "time__now", "input": {}}],
            "usage": {"input_tokens": 5, "output_tokens": 2}
        }))
        .unwrap();
        assert_eq!(reply.text, "Hi");
        assert_eq!(reply.tool_calls[0].name, "time.now");
    }
}
