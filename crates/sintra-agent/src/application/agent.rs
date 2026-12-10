//! One agent turn: completions and tool calls until the model answers.

use crate::application::compaction::Compactor;
use crate::application::prompt::{PROMPT_CACHE_KEY, messages, system_prompt};
use crate::application::tool_runner::ToolRunner;
use crate::domain::error::TurnError;
use crate::domain::events::{AgentEvent, AgentObserver};
use crate::domain::prompt_section::PromptSection;
use crate::domain::reply::{AgentReply, Step};
use sintra_llm::{
    Completion, CompletionRequest, Message, ProviderChain, ProviderError, Role, ToolCall, Usage,
};
use sintra_tools::{ToolContext, ToolRegistry};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

/// Stored in place of an empty final answer.
const EMPTY_REPLY: &str = "(no reply)";

/// Unique tool calls of one completion allowed to run. More parallel calls are
/// almost always a provider or model malfunction, and repeating the same
/// mutating call is never useful for this assistant.
const MAX_PARALLEL_TOOL_CALLS: usize = 4;

/// Limits of one turn and of the history it carries.
#[derive(Debug, Clone, Copy)]
pub struct AgentOptions {
    /// Completions with tool calls before the model must answer in text.
    pub max_tool_rounds: usize,
    /// Longest tool output passed back to the model, in characters.
    pub max_tool_output: usize,
    /// Estimated history tokens above which older messages are summarized
    /// before the turn; 0 turns summaries off.
    pub summary_after_tokens: usize,
    /// Latest messages a summary leaves word for word.
    pub summary_keep_messages: usize,
}

impl Default for AgentOptions {
    fn default() -> Self {
        Self {
            max_tool_rounds: 6,
            max_tool_output: 8_000,
            summary_after_tokens: 6_000,
            summary_keep_messages: 10,
        }
    }
}

/// Runs turns over a tool registry.
pub struct Agent {
    runner: ToolRunner,
    compactor: Compactor,
    max_tool_rounds: usize,
    sections: Vec<Arc<dyn PromptSection>>,
}

impl Agent {
    /// Creates the agent.
    pub fn new(tools: Arc<ToolRegistry>, options: AgentOptions) -> Self {
        Self {
            runner: ToolRunner::new(tools, options.max_tool_output),
            compactor: Compactor::new(options.summary_after_tokens, options.summary_keep_messages),
            max_tool_rounds: options.max_tool_rounds,
            sections: Vec::new(),
        }
    }

    /// Adds a block to the system prompt of every turn.
    pub fn with_section(mut self, section: Arc<dyn PromptSection>) -> Self {
        self.sections.push(section);
        self
    }

    /// Answers `text` from the caller in `ctx`. `history` holds earlier messages
    /// of the session without the system prompt; the turn's messages are
    /// appended to it on success, and older ones may be folded into a summary
    /// note at its start.
    pub async fn run(
        &self,
        chain: &ProviderChain,
        ctx: &ToolContext,
        history: &mut Vec<Message>,
        text: &str,
    ) -> Result<AgentReply, ProviderError> {
        self.turn(chain, ctx, history, text, None).await
    }

    /// Like [`run`](Self::run), streaming the completions and reporting each
    /// step to `observer` as it happens, ending with [`AgentEvent::Done`].
    pub async fn run_observed(
        &self,
        chain: &ProviderChain,
        ctx: &ToolContext,
        history: &mut Vec<Message>,
        text: &str,
        observer: &dyn AgentObserver,
    ) -> Result<AgentReply, ProviderError> {
        self.turn(chain, ctx, history, text, Some(observer)).await
    }

    /// Like [`run`](Self::run), or [`run_observed`](Self::run_observed) when
    /// `observer` is set, ending with [`TurnError::Cancelled`] as soon as
    /// `cancel` fires. A cancelled turn adds nothing to `history`; a summary
    /// folded in before it stays.
    pub async fn run_until_cancelled(
        &self,
        chain: &ProviderChain,
        ctx: &ToolContext,
        history: &mut Vec<Message>,
        text: &str,
        observer: Option<&dyn AgentObserver>,
        cancel: &CancellationToken,
    ) -> Result<AgentReply, TurnError> {
        // Dropping the turn is safe: every change to `history` happens between
        // awaits, so it is never left half-written.
        tokio::select! {
            biased;
            () = cancel.cancelled() => Err(TurnError::Cancelled),
            result = self.turn(chain, ctx, history, text, observer) => result.map_err(TurnError::from),
        }
    }

    async fn turn(
        &self,
        chain: &ProviderChain,
        ctx: &ToolContext,
        history: &mut Vec<Message>,
        text: &str,
        observer: Option<&dyn AgentObserver>,
    ) -> Result<AgentReply, ProviderError> {
        let emit = |event| {
            if let Some(observer) = observer {
                observer.on_event(event);
            }
        };
        let mut usage = self.compactor.summarize(chain, history).await;
        let mut turn = vec![Message::text(Role::User, text)];
        let mut steps = Vec::new();
        let registry = self.runner.tools();
        registry.begin_turn(ctx);
        let system = system_prompt(&self.sections, ctx);
        let mut trimmed = false;
        let mut round = 0;
        while round <= self.max_tool_rounds {
            // The last round forbids tool calls, which forces a text answer.
            let last = round == self.max_tool_rounds;
            // Asked every round: a tool search may promote tools mid-turn.
            let request = CompletionRequest {
                messages: messages(&system, history, &turn),
                tools: registry.visible_specs(ctx),
                max_tokens: 0,
                forbid_tool_calls: last,
                cache_key: Some(PROMPT_CACHE_KEY.to_owned()),
            };
            let completion = match self.complete(chain, &request, observer).await {
                // One retry with half the history; the turn itself stays whole.
                Err(ProviderError::ContextOverflow(reason))
                    if !trimmed && Compactor::emergency_trim(history) =>
                {
                    tracing::warn!(%reason, "context overflow, trimmed the history");
                    trimmed = true;
                    continue;
                }
                other => other?,
            };
            if let Some(counts) = completion.usage {
                emit(AgentEvent::Usage { usage: counts });
            }
            usage = Usage::add(usage, completion.usage);
            // A provider that ignores the ban gets its calls dropped, not run.
            if completion.tool_calls.is_empty() || last {
                let reply = finish(history, turn, completion, usage, steps);
                emit(AgentEvent::Done {
                    reply: reply.clone(),
                });
                return Ok(reply);
            }
            let calls = executable_calls(&completion.tool_calls);
            if calls.len() != completion.tool_calls.len() {
                tracing::warn!(
                    offered = completion.tool_calls.len(),
                    executed = calls.len(),
                    "dropped duplicate or excessive parallel tool calls"
                );
            }
            turn.push(Message {
                tool_calls: calls.clone(),
                ..Message::text(Role::Assistant, completion.text.clone())
            });
            for call in &calls {
                emit(AgentEvent::ToolStart {
                    name: call.name.clone(),
                });
                let step = match steps
                    .iter()
                    .find(|step: &&Step| step.tool == call.name && step.arguments == call.arguments)
                    .cloned()
                {
                    Some(step) => {
                        tracing::warn!(
                            tool = %call.name,
                            "reused an earlier result instead of repeating a tool side effect"
                        );
                        step
                    }
                    None => self.runner.call(ctx, call).await,
                };
                emit(AgentEvent::ToolEnd {
                    name: call.name.clone(),
                    status: step.status,
                });
                turn.push(Message {
                    tool_call_id: Some(call.id.clone()),
                    ..Message::text(Role::Tool, step.output.clone())
                });
                steps.push(step);
            }
            round += 1;
        }
        Err(ProviderError::Unavailable(
            "the agent made no completion".into(),
        ))
    }

    async fn complete(
        &self,
        chain: &ProviderChain,
        request: &CompletionRequest,
        observer: Option<&dyn AgentObserver>,
    ) -> Result<Completion, ProviderError> {
        match observer {
            None => chain.complete(request).await,
            Some(observer) => {
                let on_delta = |text: &str| {
                    observer.on_event(AgentEvent::TextDelta {
                        text: text.to_owned(),
                    });
                };
                chain.stream(request, &on_delta).await
            }
        }
    }
}

/// The calls of one completion that may run: unique by tool and arguments,
/// and bounded so a malfunctioning provider cannot turn one answer into a
/// long cascade of side effects.
fn executable_calls(calls: &[ToolCall]) -> Vec<ToolCall> {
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

fn finish(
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
