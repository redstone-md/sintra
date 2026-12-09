//! Chat with the agent from the dashboard.

use crate::domain::chat::{ChatRequest, ChatResponse};
use crate::domain::error::GatewayError;
use sintra_agent::{Agent, HistoryStore, MAX_MESSAGE_CHARS, SessionStore};
use sintra_identity::{Assurance, Principal, Role};
use sintra_llm::{LiveChain, ProviderError};
use sintra_shared::{Locale, PrincipalId};
use sintra_tools::ToolContext;
use std::sync::Arc;
use std::time::Instant;

/// Runs agent turns as the owner, who signed in with the gateway token.
/// Sessions are kept in `history` under `dashboard:<session>`.
pub struct ChatService {
    agent: Agent,
    chain: Arc<LiveChain>,
    history: Arc<dyn HistoryStore>,
}

impl ChatService {
    /// Longest message, in characters.
    pub const MAX_MESSAGE: usize = MAX_MESSAGE_CHARS;

    /// Creates the service.
    pub fn new(agent: Agent, chain: Arc<LiveChain>, history: Arc<dyn HistoryStore>) -> Self {
        Self {
            agent,
            chain,
            history,
        }
    }

    fn key(session: &str) -> String {
        format!("dashboard:{session}")
    }

    /// One turn.
    pub async fn send(&self, request: ChatRequest) -> Result<ChatResponse, GatewayError> {
        let length = request.message.trim().chars().count();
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
        let mut history = self.history.history(&key).await.map_err(storage)?;
        let started = Instant::now();
        let chain = self.chain.current();
        let reply = self
            .agent
            .run(
                &chain,
                &owner(&request.message),
                &mut history,
                request.message.trim(),
            )
            .await
            .map_err(llm_error)?;
        if let Err(error) = self.history.save(&key, history).await {
            tracing::error!(%error, "cannot save a dashboard chat");
        }
        Ok(ChatResponse {
            session,
            reply,
            elapsed_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        })
    }

    /// Forgets a session.
    pub async fn reset(&self, session: &str) -> Result<(), GatewayError> {
        self.history
            .remove(&Self::key(session))
            .await
            .map_err(storage)
    }
}

fn owner(message: &str) -> ToolContext {
    ToolContext {
        principal: Principal {
            id: PrincipalId::new("dashboard"),
            roles: vec![Role::new("owner")],
            locale: Locale::detect(message),
        },
        assurance: Assurance::Account,
        audience: 1,
    }
}

fn storage(error: sintra_agent::HistoryError) -> GatewayError {
    tracing::error!(%error, "chat history failed");
    GatewayError::Storage("cannot read or write the chat history".into())
}

fn llm_error(error: ProviderError) -> GatewayError {
    GatewayError::Llm(match error {
        ProviderError::RateLimited => "every provider is rate limited".to_owned(),
        ProviderError::Unavailable(m)
        | ProviderError::Misconfigured(m)
        | ProviderError::Rejected(m) => m,
    })
}
