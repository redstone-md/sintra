//! The command registry: answers `/help`, `/clear`, `/stop` and the rest
//! before the agent, for the chat channels and the dashboard alike.

mod choices;
mod history;
mod memory;
mod quick;
mod reminders;
mod reports;
mod turns;

pub use turns::TurnGuard;

use choices::ModelChoices;
use quick::QuickNotes;
use turns::RunningTurns;

use crate::domain::chain_source::ChainSource;
use crate::domain::command::Command;
use crate::domain::command_reply::CommandReply;
use crate::domain::notice::Notice;
use sintra_agent::{Agent, AgentReply, ConversationState, HistoryError, HistoryStore, TurnError};
use sintra_identity::ToolGate;
use sintra_llm::ProviderChain;
use sintra_memory::{Exchange, MemoryService, SharedContext};
use sintra_scheduler::Scheduler;
use sintra_tools::ToolContext;
use std::sync::Arc;
use std::time::Instant;

/// ACL capability that lets a principal switch a conversation's model.
pub const MODEL_CAPABILITY: &str = "command.model";

/// What a command produced.
#[derive(Debug, Clone, PartialEq)]
pub enum CommandOutput {
    /// A text to send back.
    Reply(String),
    /// An agent answer, from `/btw`.
    Answer(AgentReply),
    /// `/stop` cancelled the `/btw` itself; nothing to send.
    Cancelled,
}

/// Runs commands and keeps the per-conversation state they change: the
/// running turn's cancellation token and the preferred provider. Turns of the
/// channel host and the dashboard take their chain and token from here, so
/// `/model` and `/stop` reach them.
pub struct CommandService {
    agent: Agent,
    chains: Arc<dyn ChainSource>,
    history: Arc<dyn HistoryStore>,
    gate: ToolGate,
    turns: RunningTurns,
    choices: ModelChoices,
    started: Instant,
    scheduler: Option<Arc<Scheduler>>,
    memory: Option<Arc<MemoryService>>,
    shared: Option<Arc<SharedContext>>,
    states: Vec<Arc<dyn ConversationState>>,
    quick: QuickNotes,
}

impl CommandService {
    /// Creates the registry. `gate` checks [`MODEL_CAPABILITY`].
    pub fn new(
        agent: Agent,
        chains: Arc<dyn ChainSource>,
        history: Arc<dyn HistoryStore>,
        gate: ToolGate,
    ) -> Self {
        Self {
            agent,
            chains,
            history,
            gate,
            turns: RunningTurns::default(),
            choices: ModelChoices::default(),
            started: Instant::now(),
            scheduler: None,
            memory: None,
            shared: None,
            states: Vec::new(),
            quick: QuickNotes::default(),
        }
    }

    /// Adds the scheduler behind `/reminders` and the timer fast path.
    pub fn with_scheduler(mut self, scheduler: Arc<Scheduler>) -> Self {
        self.scheduler = Some(scheduler);
        self
    }

    /// Adds the long-term memory behind `/memory` and `/profile`.
    pub fn with_memory(mut self, memory: Arc<MemoryService>) -> Self {
        self.memory = Some(memory);
        self
    }

    /// Adds the log that lets each person's conversations see each other.
    pub fn with_shared_context(mut self, shared: Arc<SharedContext>) -> Self {
        self.shared = Some(shared);
        self
    }

    /// Adds state kept per conversation that `/clear` wipes with the history.
    pub fn with_conversation_state(mut self, state: Arc<dyn ConversationState>) -> Self {
        self.states.push(state);
        self
    }

    /// Logs a finished turn of conversation `key` for the speaker's other
    /// conversations; `reply` is what they read or heard.
    pub async fn share_turn(
        &self,
        key: &str,
        ctx: &ToolContext,
        voice: bool,
        request: &str,
        reply: &str,
    ) {
        if let Some(shared) = &self.shared {
            let exchange = Exchange {
                place: key,
                voice,
                private: ctx.audience <= 1,
                request,
                reply,
            };
            shared.record(&ctx.principal.id, exchange).await;
        }
    }

    /// Forgets conversation `key`: its history, a summary waiting for it,
    /// the state kept beside it, such as its active skills, and what the
    /// speaker's other conversations see of it.
    pub async fn forget(&self, key: &str) -> Result<(), HistoryError> {
        self.history.remove(key).await?;
        self.quick.take(key);
        self.agent.forget(key);
        for state in &self.states {
            state.forget(key).await;
        }
        if let Some(shared) = &self.shared {
            shared.forget_place(key).await;
        }
        Ok(())
    }

    /// The scheduler, when reminders are set up.
    pub fn scheduler(&self) -> Option<&Arc<Scheduler>> {
        self.scheduler.as_ref()
    }

    /// The access policy, for actions that run without a turn.
    pub fn gate(&self) -> &ToolGate {
        &self.gate
    }

    /// The agent that runs turns and `/btw`.
    pub fn agent(&self) -> &Agent {
        &self.agent
    }

    /// Where conversations are kept.
    pub fn history(&self) -> &Arc<dyn HistoryStore> {
        &self.history
    }

    /// Registers a turn of conversation `key`, so `/stop` can cancel it.
    pub fn begin_turn(&self, key: &str) -> TurnGuard<'_> {
        self.turns.begin(key)
    }

    /// The chain for a turn of `key`: the configured order, with the provider
    /// chosen by `/model` first while it is still configured.
    pub fn chain(&self, key: &str) -> Arc<ProviderChain> {
        let base = self.chains.current();
        self.choices
            .get(key)
            .and_then(|name| base.preferring(&name))
            .map_or(base, Arc::new)
    }

    /// Runs `command` for conversation `key` on behalf of `ctx.principal`.
    pub async fn execute(&self, command: &Command, key: &str, ctx: &ToolContext) -> CommandOutput {
        let reply = match command {
            Command::Start => CommandReply::Start,
            Command::Help => CommandReply::Help,
            Command::Clear => match self.forget(key).await {
                Ok(()) => CommandReply::Cleared,
                Err(error) => {
                    tracing::warn!(%key, %error, "cannot clear the history");
                    CommandReply::StorageFailed
                }
            },
            Command::Stop if self.turns.cancel(key) => CommandReply::Stopped,
            Command::Stop => CommandReply::NothingToStop,
            Command::Context => match self.context(key).await {
                Some(report) => CommandReply::Context(report),
                None => CommandReply::StorageFailed,
            },
            Command::Btw(question) if question.is_empty() => CommandReply::BtwUsage,
            Command::Btw(question) => return self.btw(key, ctx, question).await,
            Command::Model(None) => CommandReply::Model(self.model_choice(key)),
            Command::Model(Some(name)) => self.switch_model(key, ctx, name),
            Command::Status => CommandReply::Status(self.status(key)),
            Command::Reminders(argument) => {
                return CommandOutput::Reply(self.reminders(ctx, argument.as_deref()).await);
            }
            Command::Memory(argument) => {
                return CommandOutput::Reply(self.memory(ctx, argument.as_deref()).await);
            }
            Command::Profile => return CommandOutput::Reply(self.profile(ctx).await),
            // `/use <skill>` runs as a turn; only the bare command gets here.
            Command::Use(_) => CommandReply::UseUsage,
        };
        CommandOutput::Reply(reply.text(ctx.principal.locale))
    }

    /// Answers `question` with the conversation in view and saves nothing.
    async fn btw(&self, key: &str, ctx: &ToolContext, question: &str) -> CommandOutput {
        let mut history = match self.history.history(key).await {
            Ok(history) => history,
            Err(error) => {
                tracing::warn!(%key, %error, "answering /btw without history");
                Vec::new()
            }
        };
        let guard = self.begin_turn(key);
        let chain = self.chain(key);
        let result = self
            .agent
            .run_until_cancelled(&chain, ctx, &mut history, question, None, guard.token())
            .await;
        match result {
            Ok(reply) => CommandOutput::Answer(reply),
            Err(TurnError::Cancelled) => CommandOutput::Cancelled,
            Err(TurnError::Provider(error)) => {
                tracing::warn!(kind = error.kind(), "no provider answered /btw");
                CommandOutput::Reply(Notice::LlmUnavailable.text(ctx.principal.locale))
            }
        }
    }
}
