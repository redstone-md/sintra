//! Request body of the Codex backend's `POST /responses` (the Responses API).

use crate::domain::message::{Message, Role};
use crate::domain::provider::CompletionRequest;
use crate::infrastructure::wire::encode_tool_name;
use serde_json::{Value, json};

/// The backend refuses requests without instructions.
const DEFAULT_INSTRUCTIONS: &str = "You are a helpful assistant.";

/// The body. Leading system messages become `instructions`; later ones
/// (summaries) stay in place as developer messages. Nothing is stored at
/// OpenAI (`store: false`), so the whole history goes with every turn. No
/// `max_output_tokens`: the backend rejects it.
pub(crate) fn body(model: &str, request: &CompletionRequest) -> Value {
    let leading = request
        .messages
        .iter()
        .take_while(|m| m.role == Role::System)
        .count();
    let instructions: Vec<&str> = request.messages[..leading]
        .iter()
        .map(|m| m.content.as_str())
        .filter(|text| !text.is_empty())
        .collect();
    let instructions = if instructions.is_empty() {
        DEFAULT_INSTRUCTIONS.to_owned()
    } else {
        instructions.join("\n\n")
    };
    let mut input = Vec::new();
    for message in &request.messages[leading..] {
        push_items(&mut input, message);
    }
    let mut body = json!({
        "model": model,
        "instructions": instructions,
        "input": input,
        "store": false,
        "stream": true,
    });
    if !request.tools.is_empty() {
        let tools: Vec<Value> = request
            .tools
            .iter()
            .map(|tool| {
                json!({
                    "type": "function",
                    "name": encode_tool_name(&tool.name),
                    "description": tool.description,
                    "parameters": tool.parameters,
                    "strict": false,
                })
            })
            .collect();
        body["tools"] = Value::Array(tools);
        body["tool_choice"] = json!(if request.forbid_tool_calls {
            "none"
        } else {
            "auto"
        });
        body["parallel_tool_calls"] = json!(true);
    }
    if let Some(key) = &request.cache_key {
        body["prompt_cache_key"] = json!(key);
    }
    body
}

/// One chat message as Responses input items: a message, function calls or a
/// function call output.
fn push_items(input: &mut Vec<Value>, message: &Message) {
    let text = |role: &str, kind: &str| {
        json!({
            "type": "message",
            "role": role,
            "content": [{ "type": kind, "text": message.content }],
        })
    };
    match message.role {
        Role::System => input.push(text("developer", "input_text")),
        Role::User => input.push(text("user", "input_text")),
        Role::Assistant => {
            if !message.content.is_empty() {
                input.push(text("assistant", "output_text"));
            }
            input.extend(message.tool_calls.iter().map(|call| {
                json!({
                    "type": "function_call",
                    "call_id": call.id,
                    "name": encode_tool_name(&call.name),
                    "arguments": call.arguments.to_string(),
                })
            }));
        }
        Role::Tool => input.push(json!({
            "type": "function_call_output",
            "call_id": message.tool_call_id.as_deref().unwrap_or_default(),
            "output": message.content,
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::body;
    use crate::domain::message::{Message, Role, ToolCall, ToolSpec};
    use crate::domain::provider::CompletionRequest;
    use serde_json::json;

    #[test]
    fn chat_history_maps_to_responses_items() {
        let request = CompletionRequest {
            messages: vec![
                Message::text(Role::System, "Be brief."),
                Message::text(Role::User, "time?"),
                Message {
                    tool_calls: vec![ToolCall {
                        id: "call_1".into(),
                        name: "time.now".into(),
                        arguments: json!({"tz": "UTC"}),
                    }],
                    ..Message::text(Role::Assistant, "")
                },
                Message {
                    tool_call_id: Some("call_1".into()),
                    ..Message::text(Role::Tool, "14:05")
                },
            ],
            tools: vec![ToolSpec {
                name: "time.now".into(),
                description: "Current time".into(),
                parameters: json!({"type": "object"}),
            }],
            max_tokens: 200,
            ..CompletionRequest::default()
        };
        let body = body("gpt-5.5", &request);
        assert_eq!(body["instructions"], "Be brief.");
        assert_eq!(body["store"], false);
        assert_eq!(body["stream"], true);
        assert!(body.get("max_output_tokens").is_none());
        let input = body["input"].as_array().unwrap();
        assert_eq!(input.len(), 3);
        assert_eq!(
            input[0]["content"][0],
            json!({"type": "input_text", "text": "time?"})
        );
        assert_eq!(input[1]["type"], "function_call");
        assert_eq!(input[1]["name"], "time__now");
        assert_eq!(input[1]["arguments"], "{\"tz\":\"UTC\"}");
        assert_eq!(
            input[2],
            json!({"type": "function_call_output", "call_id": "call_1", "output": "14:05"})
        );
        assert_eq!(body["tools"][0]["name"], "time__now");
        assert_eq!(body["tool_choice"], "auto");

        let bare = super::body("m", &CompletionRequest::default());
        assert!(!bare["instructions"].as_str().unwrap().is_empty());
    }
}
