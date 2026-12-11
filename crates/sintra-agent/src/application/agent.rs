//! One agent turn: completions and tool calls until the model answers.

use crate::application::compaction::Compactor;
use crate::application::completion::{MarkupRetry, complete};
use crate::application::context::ContextKeeper;
pub use crate::application::options::AgentOptions;
use crate::application::prompt::{PROMPT_CACHE_KEY, messages, system_prompt};
use crate::application::tool_runner::ToolRunner;
use crate::application::turn_context::gather;
use crate::application::turn_end::{executable_calls, finish};
use crate::domain::error::TurnError;
use crate::domain::events::{AgentEvent, AgentObserver};
use crate::domain::prompt_section::PromptSection;
use crate::domain::reply::{AgentReply, Step};
use crate::domain::spoken::SpokenRequest;
use crate::domain::turn_context::TurnContext;
use sintra_llm::{CompletionRequest, Message, ProviderChain, ProviderError, Role, Usage};
use sintra_tools::{ToolContext, ToolRegistry};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

/// How a reply reaches the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style<'a> {
    /// Read on a screen.
    Text,
    /// Spoken aloud in a voice room, with who is in it.
    Spoken { room: Option<&'a str> },
}

/// Runs turns over a tool registry.
pub struct Agent {
    pub(crate) runner: ToolRunner,
    pub(crate) context: ContextKeeper,
    max_tool_rounds: usize,
    contexts: Vec<Arc<dyn TurnContext>>,
    pub(crate) sections: Vec<Arc<dyn PromptSection>>,
}

impl Agent {
    /// Creates the agent.
    pub fn new(tools: Arc<ToolRegistry>, options: AgentOptions) -> Self {
        Self {
            runner: ToolRunner::new(tools, options.max_tool_output),
            context: ContextKeeper::new(options.context, options.summary_keep_messages),
            max_tool_rounds: options.max_tool_rounds,
            sections: Vec::new(),
            contexts: Vec::new(),
        }
    }

    /// Name and capability of every built-in tool, for the dashboard's view
    /// of what each role may use.
    pub fn tool_capabilities(&self) -> Vec<(String, String)> {
        self.runner.tools().capabilities()
    }

    /// Adds a block to the system prompt of every turn.
    pub fn with_section(mut self, section: Arc<dyn PromptSection>) -> Self {
        self.sections.push(section);
        self
    }

    /// Adds a per-turn block to the system prompt that may look things up
    /// for the message, such as the speaker's memory.
    pub fn with_turn_context(mut self, context: Arc<dyn TurnContext>) -> Self {
        self.contexts.push(context);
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
        self.turn(chain, ctx, history, (text, Style::Text), None)
            .await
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
        self.turn(chain, ctx, history, (text, Style::Text), Some(observer))
            .await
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
        let turn = self.turn(chain, ctx, history, (text, Style::Text), observer);
        cancellable(turn, cancel).await
    }

    /// Like [`run_until_cancelled`](Self::run_until_cancelled) for a reply
    /// spoken in a voice room: the model is asked for short spoken-style
    /// answers, and `observer` gets the text to speak as it is written.
    pub async fn run_spoken(
        &self,
        chain: &ProviderChain,
        ctx: &ToolContext,
        history: &mut Vec<Message>,
        request: SpokenRequest<'_>,
        observer: &dyn AgentObserver,
        cancel: &CancellationToken,
    ) -> Result<AgentReply, TurnError> {
        let style = Style::Spoken { room: request.room };
        let turn = self.turn(chain, ctx, history, (request.text, style), Some(observer));
        cancellable(turn, cancel).await
    }

    async fn turn(
        &self,
        chain: &ProviderChain,
        ctx: &ToolContext,
        history: &mut Vec<Message>,
        (text, style): (&str, Style<'_>),
        observer: Option<&dyn AgentObserver>,
    ) -> Result<AgentReply, ProviderError> {
        let emit = |event| {
            if let Some(observer) = observer {
                observer.on_event(event);
            }
        };
        let mut turn = vec![Message::text(Role::User, text)];
        let mut steps = Vec::new();
        let registry = self.runner.tools();
        registry.begin_turn(ctx);
        let spoken = matches!(style, Style::Spoken { .. });
        let mut system = system_prompt(&self.sections, ctx, spoken);
        if let Style::Spoken { room: Some(room) } = style {
            system.push(Message::text(Role::System, room));
        }
        let context =
            sintra_metrics::Trace::current().map(|t| t.span(sintra_metrics::Stage::Context, None));
        let personal = gather(&self.contexts, ctx, text).await;
        drop(context);
        if let Some(personal) = personal {
            system.push(Message::text(Role::System, personal));
        }
        let budget = self
            .context
            .budget(chain, &system, &registry.visible_specs(ctx));
        let mut usage = self.context.fit(chain, history, &budget).await;
        let mut trimmed = false;
        let mut retry = MarkupRetry::default();
        let mut round = 0;
        while round <= self.max_tool_rounds {
            // The last round forbids tool calls, which forces a text answer.
            let last = round == self.max_tool_rounds;
            // Asked every round: a tool search may promote tools mid-turn.
            let mut messages = messages(&system, history, &turn);
            retry.apply(&mut messages);
            let request = CompletionRequest {
                messages,
                tools: registry.visible_specs(ctx),
                max_tokens: 0,
                forbid_tool_calls: last,
                cache_key: Some(PROMPT_CACHE_KEY.to_owned()),
            };
            let completion = match complete(chain, &request, observer).await {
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
            if !last && retry.wanted(&completion) {
                continue;
            }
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
}

/// Ends the turn with [`TurnError::Cancelled`] as soon as `cancel` fires.
/// Dropping the turn is safe: every change to the history happens between
/// awaits, so it is never left half-written.
async fn cancellable(
    turn: impl Future<Output = Result<AgentReply, ProviderError>>,
    cancel: &CancellationToken,
) -> Result<AgentReply, TurnError> {
    tokio::select! {
        biased;
        () = cancel.cancelled() => Err(TurnError::Cancelled),
        result = turn => result.map_err(TurnError::from),
    }
}
