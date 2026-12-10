//! The end of a completion: which tool calls run, and the reply that is kept.

use crate::domain::reply::{AgentReply, Step};
use sintra_llm::{Completion, Message, Role, ToolCall, Usage};

/// Unique tool calls of one completion allowed to run. More parallel calls are
/// almost always a provider or model malfunction, and repeating the same
/// mutating call is never useful for this assistant.
const MAX_PARALLEL_TOOL_CALLS: usize = 4;

/// Stored in place of an empty final answer.
const EMPTY_REPLY: &str = "(no reply)";

/// The calls of one completion that may run: unique by tool and arguments,
/// and bounded so a malfunctioning provider cannot turn one answer into a
/// long cascade of side effects.
pub(crate) fn executable_calls(calls: &[ToolCall]) -> Vec<ToolCall> {
    let mut unique = Vec::new();
    for call in calls {
        if unique
            .iter()
            .any(|seen: &&ToolCall| seen.name == call.name && seen.arguments == call.arguments)
        {
            continue;
        }
        unique.push(call);
        if unique.len() == MAX_PARALLEL_TOOL_CALLS {
            break;
        }
    }
    unique.into_iter().cloned().collect()
}

pub(crate) fn finish(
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
