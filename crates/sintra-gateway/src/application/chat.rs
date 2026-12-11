//! Chat with the agent from the dashboard.

use crate::domain::chat::{ChatRequest, ChatResponse};
use crate::domain::error::GatewayError;
use sintra_agent::{AgentReply, MAX_MESSAGE_CHARS, SessionStore, TurnError};
use sintra_host::{Command, CommandOutput, CommandService};
use sintra_identity::{Assurance, Directory};
use sintra_llm::ProviderError;
use sintra_shared::Locale;
use sintra_tools::ToolContext;
use std::sync::Arc;
use std::time::Instant;

/// Runs agent turns and commands as the owner, who signed in with the gateway
/// token: the `acl.toml` owner, so the dashboard shares their memory with
/// their channel accounts. Sessions are kept under `dashboard:<session>` in
/// the history the channels share, through the same [`CommandService`].
pub struct ChatService {
    commands: Arc<CommandService>,
    directory: Directory,
}

impl ChatService {
    /// Longest message, in characters.
    pub const MAX_MESSAGE: usize = MAX_MESSAGE_CHARS;

    /// Principal id of the dashboard when `acl.toml` lists no owner.
    pub const FALLBACK_PRINCIPAL: &str = "dashboard";

    /// Creates the service; `directory` names the owner.
    pub fn new(commands: Arc<CommandService>, directory: Directory) -> Self {
        Self {
            commands,
            directory,
        }
    }

    fn key(session: &str) -> String {
        format!("dashboard:{session}")
    }

    /// One turn, or one command such as `/context` or `/stop`.
    pub async fn send(&self, request: ChatRequest) -> Result<ChatResponse, GatewayError> {
        let message = request.message.trim();
        let length = message.chars().count();
        if length == 0 || length > Self::MAX_MESSAGE {
            return Err(GatewayError::InvalidMessage {
                max_chars: Self::MAX_MESSAGE,
            });
        }
        let session = request
            .session
            .filter(|s| !s.is_empty() && s.len() <= 64)
            .unwrap_or_else(SessionStore::new_id);
        let key = Self::key(&session);
        let started = Instant::now();
        let ctx = self.owner(&key, message);
        let skill_turn = Command::skill_turn(message);
        let message = skill_turn.as_deref().unwrap_or(message);
        let reply = match Command::parse(message) {
            Some(command) => match self.commands.execute(&command, &key, &ctx).await {
                CommandOutput::Reply(text) => note(text),
                CommandOutput::Answer(reply) => reply,
                CommandOutput::Cancelled => return Err(GatewayError::Cancelled),
            },
            None => {
                let trace = sintra_metrics::Trace::begin("dashboard", false);
                trace.scope(self.turn(&key, &ctx, message)).await?
            }
        };
        Ok(ChatResponse {
            session,
            reply,
            elapsed_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        })
    }

    async fn turn(
        &self,
        key: &str,
        ctx: &ToolContext,
        message: &str,
    ) -> Result<AgentReply, GatewayError> {
        let mut history = self.commands.load_history(key).await.map_err(storage)?;
        let guard = self.commands.begin_turn(key);
        let chain = self.commands.chain(key);
        let reply = self
            .commands
            .agent()
            .run_until_cancelled(&chain, ctx, &mut history, message, None, guard.token())
            .await
            .map_err(|error| match error {
                TurnError::Cancelled => GatewayError::Cancelled,
                TurnError::Provider(error) => llm_error(error),
            })?;
        drop(guard);
        let saved = self.commands.save_history(key, ctx, chain, history).await;
        if let Err(error) = saved {
            tracing::error!(%error, "cannot save a dashboard chat");
        }
        self.commands
            .share_turn(key, ctx, false, message, &reply.reply)
            .await;
        Ok(reply)
    }

    fn owner(&self, key: &str, message: &str) -> ToolContext {
        ToolContext {
            principal: self
                .directory
                .owner_principal(Self::FALLBACK_PRINCIPAL, Locale::detect(message)),
            assurance: Assurance::Account,
            audience: 1,
            origin: None,
            conversation: Some(key.to_owned()),
        }
    }

    /// Forgets a session.
    pub async fn reset(&self, session: &str) -> Result<(), GatewayError> {
        self.commands
            .forget(&Self::key(session))
            .await
            .map_err(storage)
    }
}

/// A command's text as a reply without a provider, model or usage.
fn note(text: String) -> AgentReply {
    AgentReply {
        reply: text,
        provider: String::new(),
        model: String::new(),
        usage: None,
        steps: Vec::new(),
    }
}

fn storage(error: sintra_agent::HistoryError) -> GatewayError {
    tracing::error!(%error, "chat history failed");
    GatewayError::Storage("cannot read or write the chat history".into())
}

fn llm_error(error: ProviderError) -> GatewayError {
    GatewayError::Llm(match error {
        ProviderError::RateLimited => "every provider is rate limited".to_owned(),
        other => other.detail(),
    })
}
