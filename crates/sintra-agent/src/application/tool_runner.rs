//! Runs one tool call the model asked for, behind the ACL.

use crate::domain::reply::{Step, StepStatus};
use serde_json::Value;
use sintra_identity::Decision;
use sintra_llm::{INVALID_JSON, ToolCall};
use sintra_metrics::{Activity, Stage, Trace, emit};
use sintra_tools::{ToolContext, ToolRegistry};
use std::sync::Arc;
use std::time::Instant;

/// Checks, validates and runs tool calls, and shapes their output for the
/// model.
pub(crate) struct ToolRunner {
    tools: Arc<ToolRegistry>,
    max_output: usize,
}

impl ToolRunner {
    pub(crate) fn new(tools: Arc<ToolRegistry>, max_output: usize) -> Self {
        Self { tools, max_output }
    }

    pub(crate) fn tools(&self) -> &ToolRegistry {
        &self.tools
    }

    /// The step for `call`; every failure becomes a step the model can read.
    pub(crate) async fn call(&self, ctx: &ToolContext, call: &ToolCall) -> Step {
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
        let span = Trace::current().map(|t| t.span(Stage::Tool, Some(call.name.clone())));
        let started = Instant::now();
        let result = tool.call(ctx, call.arguments.clone()).await;
        drop(span);
        let outcome = if result.is_ok() { "ok" } else { "error" };
        let labels = [("tool", call.name.clone()), ("outcome", outcome.to_owned())];
        metrics::histogram!("tool.call_ms", &labels)
            .record(started.elapsed().as_secs_f64() * 1000.0);
        if result.is_err() {
            // The tool name only: the error text may quote the arguments.
            emit(Activity::Error {
                component: "tool".to_owned(),
                kind: call.name.clone(),
            });
        }
        match result {
            Ok(output) => {
                let content = truncate(&output.content, self.max_output);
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

/// Cuts `text` to `max_chars` characters, marking the cut.
pub(crate) fn truncate(text: &str, max_chars: usize) -> String {
    match text.char_indices().nth(max_chars) {
        Some((cut, _)) => format!("{}… [truncated]", &text[..cut]),
        None => text.to_owned(),
    }
}
