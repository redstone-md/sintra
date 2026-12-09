//! Chat with the agent from the dashboard.

use crate::domain::chat::{ChatRequest, ChatResponse};
use crate::domain::error::GatewayError;
use sintra_agent::{Agent, SessionStore};
use sintra_identity::{Assurance, Principal, Role};
use sintra_llm::{LiveChain, ProviderError};
use sintra_shared::{Locale, PrincipalId};
use sintra_tools::ToolContext;
use std::sync::Arc;
use std::time::Instant;

/// Runs agent turns as the owner, who signed in with the gateway token.
pub struct ChatService {
    agent: Agent,
    chain: Arc<LiveChain>,
    sessions: SessionStore,
}

impl ChatService {
    /// Longest message, in characters.
    pub const MAX_MESSAGE: usize = 4_000;
    /// Sessions kept in memory.
    pub const MAX_SESSIONS: usize = 32;
    /// Messages kept per session.
    pub const MAX_HISTORY: usize = 40;

    /// Creates the service.
    pub fn new(agent: Agent, chain: Arc<LiveChain>) -> Self {
        Self {
            agent,
            chain,
            sessions: SessionStore::new(Self::MAX_SESSIONS, Self::MAX_HISTORY),
        }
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
        let mut history = self.sessions.history(&session);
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
        self.sessions.save(&session, history);
        Ok(ChatResponse {
            session,
            reply,
            elapsed_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        })
    }

    /// Forgets a session.
    pub fn reset(&self, session: &str) {
        self.sessions.remove(session);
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

fn llm_error(error: ProviderError) -> GatewayError {
    GatewayError::Llm(match error {
        ProviderError::RateLimited => "every provider is rate limited".to_owned(),
        ProviderError::Unavailable(m)
        | ProviderError::Misconfigured(m)
        | ProviderError::Rejected(m) => m,
    })
}
