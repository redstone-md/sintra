//! Repairs a completion whose tool calls came back as text, whichever
//! provider answered.

use crate::domain::leaked::Recovered;
use crate::domain::message::ToolCall;
use crate::domain::provider::Completion;
use crate::infrastructure::wire::decode_tool_name;

/// Moves leaked tool-call markup out of `completion.text`: readable calls
/// join the tool calls, the rest is marked malformed. Plain text is left
/// exactly as it was.
pub(crate) fn repair(mut completion: Completion) -> Completion {
    let Some(recovered) = Recovered::from_text(&completion.text) else {
        return completion;
    };
    tracing::warn!(
        provider = %completion.provider,
        model = %completion.model,
        calls = recovered.calls.len(),
        malformed = recovered.malformed,
        "provider returned tool-call markup as text"
    );
    completion.text = recovered.text;
    completion.malformed_tool_markup = recovered.malformed;
    completion
        .tool_calls
        .extend(recovered.calls.into_iter().map(|call| ToolCall {
            // Ids must be unique across a stored history, which outlives
            // the process.
            id: format!("call_{}", uuid::Uuid::new_v4().simple()),
            name: decode_tool_name(&call.name),
            arguments: call.arguments,
        }));
    completion
}
