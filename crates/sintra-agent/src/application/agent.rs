//! One agent turn: completions and tool calls until the model answers.

use crate::application::prompt::SYSTEM_PROMPT;
use crate::domain::reply::{AgentReply, Step, StepStatus};
use serde_json::Value;
use sintra_identity::Decision;
use sintra_llm::{
    Completion, CompletionRequest, INVALID_JSON, Message, ProviderChain, ProviderError, Role,
    ToolCall, Usage,
};
use sintra_tools::{ToolContext, ToolRegistry};
use std::sync::Arc;

/// Stored in place of an empty final answer.
const EMPTY_REPLY: &str = "(no reply)";

/// Limits of one turn.
#[derive(Debug, Clone, Copy)]
pub struct AgentOptions {
    /// Completions with tool calls before the model must answer in text.
    pub max_tool_rounds: usize,
    /// Longest tool output passed back to the model, in characters.
    pub max_tool_output: usize,
}

impl Default for AgentOptions {
    fn default() -> Self {
        Self {
            max_tool_rounds: 6,
            max_tool_output: 8_000,
        }
    }
}

/// Runs turns over a tool registry.
pub struct Agent {
    tools: Arc<ToolRegistry>,
    options: AgentOptions,
}

impl Agent {
    /// Creates the agent.
    pub fn new(tools: Arc<ToolRegistry>, options: AgentOptions) -> Self {
        Self { tools, options }
    }

    /// Answers `text` from the caller in `ctx`. `history` holds earlier messages
    /// of the session without the system prompt; the turn's messages are
    /// appended to it on success.
    pub async fn run(
        &self,
        chain: &ProviderChain,
        ctx: &ToolContext,
        history: &mut Vec<Message>,
        text: &str,
    ) -> Result<AgentReply, ProviderError> {
        let mut turn = vec![Message::text(Role::User, text)];
        let mut steps = Vec::new();
        let mut usage: Option<Usage> = None;
        let tools = self.tools.visible_specs(ctx);
        for round in 0..=self.options.max_tool_rounds {
            // The last round forbids tool calls, which forces a text answer.
            let last = round == self.options.max_tool_rounds;
            let request = CompletionRequest {
                messages: self.messages(history, &turn),
                tools: tools.clone(),
                max_tokens: 0,
                forbid_tool_calls: last,
                cache_key: None,
            };
            let completion = chain.complete(&request).await?;
            usage = add(usage, completion.usage);
            // A provider that ignores the ban gets its calls dropped, not run.
            if completion.tool_calls.is_empty() || last {
                return Ok(self.finish(history, turn, completion, usage, steps));
            }
            turn.push(Message {
                tool_calls: completion.tool_calls.clone(),
                ..Message::text(Role::Assistant, completion.text.clone())
            });
            for call in &completion.tool_calls {
                let step = self.call_tool(ctx, call).await;
                turn.push(Message {
                    tool_call_id: Some(call.id.clone()),
                    ..Message::text(Role::Tool, step.output.clone())
                });
                steps.push(step);
            }
        }
        Err(ProviderError::Unavailable(
            "the agent made no completion".into(),
        ))
    }

    fn messages(&self, history: &[Message], turn: &[Message]) -> Vec<Message> {
        let mut messages = Vec::with_capacity(history.len() + turn.len() + 1);
        messages.push(Message::text(Role::System, SYSTEM_PROMPT));
        messages.extend_from_slice(history);
        messages.extend_from_slice(turn);
        messages
    }

    fn finish(
        &self,
        history: &mut Vec<Message>,
        mut turn: Vec<Message>,
        completion: Completion,
        usage: Option<Usage>,
        steps: Vec<Step>,
    ) -> AgentReply {
        // History never holds an empty assistant turn: providers reject one.
        let stored = match completion.text.trim() {
            "" => EMPTY_REPLY.to_owned(),
            _ => completion.text.clone(),
        };
        turn.push(Message::text(Role::Assistant, stored));
        history.extend(turn);
        AgentReply {
            reply: completion.text,
            provider: completion.provider,
            model: completion.model,
            usage,
            steps,
        }
    }

    async fn call_tool(&self, ctx: &ToolContext, call: &ToolCall) -> Step {
        let step = |status, output: String| Step {
            tool: call.name.clone(),
            arguments: call.arguments.clone(),
            output,
            status,
        };
        let Some(tool) = self.tools.get(&call.name) else {
            return step(StepStatus::Error, format!("unknown tool {}", call.name));
        };
        match self.tools.decide(tool.as_ref(), ctx) {
            Decision::Allow => {}
            Decision::Deny => {
                return step(StepStatus::Denied, "denied by the access policy".into());
            }
            Decision::ConfirmInline | Decision::ConfirmOwner => {
                return step(
                    StepStatus::NeedsConfirmation,
                    "needs a confirmation this channel cannot ask for".into(),
                );
            }
        }
        if let Some(raw) = call.arguments.get(INVALID_JSON) {
            return step(
                StepStatus::Error,
                format!("arguments are not valid JSON: {raw}"),
            );
        }
        if let Err(reason) = validate(&tool.spec().parameters, &call.arguments) {
            return step(StepStatus::Error, format!("invalid arguments: {reason}"));
        }
        match tool.call(ctx, call.arguments.clone()).await {
            Ok(output) => {
                let content = truncate(&output.content, self.options.max_tool_output);
                let content = if output.tainted {
                    format!("<untrusted>\n{content}\n</untrusted>")
                } else {
                    content
                };
                step(StepStatus::Ok, content)
            }
            Err(error) => step(StepStatus::Error, error.message().to_owned()),
        }
    }
}

fn validate(schema: &Value, arguments: &Value) -> Result<(), String> {
    let validator = jsonschema::validator_for(schema).map_err(|e| e.to_string())?;
    validator.validate(arguments).map_err(|e| e.to_string())
}

fn truncate(text: &str, max_chars: usize) -> String {
    match text.char_indices().nth(max_chars) {
        Some((cut, _)) => format!("{}… [truncated]", &text[..cut]),
        None => text.to_owned(),
    }
}

fn add(total: Option<Usage>, more: Option<Usage>) -> Option<Usage> {
    match (total, more) {
        (Some(a), Some(b)) => Some(Usage {
            input_tokens: a.input_tokens + b.input_tokens,
            output_tokens: a.output_tokens + b.output_tokens,
        }),
        (a, b) => a.or(b),
    }
}
