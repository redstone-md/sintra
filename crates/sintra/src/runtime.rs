//! Wires the configuration, keys, access policy, LLM chain and agent that every
//! command shares.

use crate::extensions::Extensions;
use sintra_agent::{Agent, AgentOptions, SqliteHistory};
use sintra_config::{ChatgptAuthStore, ConfigStore, SecretStore};
use sintra_identity::{Acl, ToolGate};
use sintra_llm::{ChatgptOAuth, ChatgptSession, LiveChain, ProviderFactory};
use sintra_scheduler::Scheduler;
use sintra_shared::StateStore;
use sintra_tools::{
    Everyday, ToolRegistry, register_builtin, register_everyday, register_schedule, register_voice,
};
use sintra_voice::VoiceControl;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Conversations kept per namespace (`dashboard`, `cli`, each channel); older
/// ones are pruned.
const HISTORY_SESSIONS: usize = 500;

/// Shared services of a running Sintra.
pub struct Runtime {
    pub store: Arc<ConfigStore>,
    pub secrets: Arc<SecretStore>,
    pub chain: Arc<LiveChain>,
    pub chatgpt: Arc<ChatgptSession>,
    pub acl: Acl,
    pub extensions: Extensions,
}

impl Runtime {
    /// Loads the configuration, the secrets file and `acl.toml` (both by
    /// default beside the configuration). Without `acl.toml` only the owner
    /// uses tools and channel messages are ignored.
    pub fn load(
        config: &Path,
        secrets: Option<PathBuf>,
        acl: Option<PathBuf>,
    ) -> anyhow::Result<Self> {
        install_tls_provider()?;
        let store = Arc::new(ConfigStore::load(config)?);
        let secrets_path = secrets.unwrap_or_else(|| SecretStore::beside(config));
        let secrets = Arc::new(SecretStore::load(&secrets_path)?);
        let chatgpt = chatgpt_session(config)?;
        let factory = ProviderFactory::new(secrets.clone(), chatgpt.clone())
            .map_err(|e| anyhow::anyhow!("cannot create the HTTP client: {e:?}"))?;
        let chain = Arc::new(LiveChain::new(store.clone(), factory));
        let acl_path = acl.unwrap_or_else(|| Acl::beside(config));
        let acl = match Acl::load(&acl_path)? {
            Some(acl) => {
                tracing::info!(path = %acl_path.display(), "access policy loaded");
                acl
            }
            None => {
                tracing::info!(
                    path = %acl_path.display(),
                    "no acl.toml: only the owner uses tools and channel messages are ignored"
                );
                Acl::owner_only()
            }
        };
        let extensions = Extensions::load(&store, &secrets)?;
        Ok(Self {
            store,
            secrets,
            chain,
            chatgpt,
            acl,
            extensions,
        })
    }

    /// The agent with the built-in, MCP and skill tools behind the access
    /// policy, limited by `[agent]` and `[tools]` as configured at start.
    /// Notes and lists are kept in `state`.
    pub fn agent(&self, state: Arc<dyn StateStore>) -> anyhow::Result<Agent> {
        self.agent_with(None, None, state)
    }

    /// The agent, with the music and voice tools when `voice` is set and the
    /// timer, reminder and message tools when `scheduler` is.
    pub fn agent_with(
        &self,
        voice: Option<Arc<dyn VoiceControl>>,
        scheduler: Option<Arc<Scheduler>>,
        state: Arc<dyn StateStore>,
    ) -> anyhow::Result<Agent> {
        let gate = ToolGate::new(self.acl.policy.clone());
        let mut tools = ToolRegistry::new(gate.clone());
        register_builtin(&mut tools);
        let everyday = Everyday {
            config: self.store.clone(),
            secrets: self.secrets.clone(),
            state: Some(state),
        };
        register_everyday(&mut tools, everyday)
            .map_err(|e| anyhow::anyhow!("cannot set up the tools: {}", e.message()))?;
        self.extensions.register(&mut tools);
        if let Some(voice) = voice {
            register_voice(&mut tools, voice);
        }
        if let Some(scheduler) = scheduler {
            register_schedule(&mut tools, scheduler);
        }
        let config = self.store.get().agent;
        let options = AgentOptions {
            max_tool_rounds: config.max_tool_rounds,
            summary_after_tokens: config.summary_after_tokens,
            summary_keep_messages: config.summary_keep_messages,
            ..AgentOptions::default()
        };
        Ok(self
            .extensions
            .extend(Agent::new(Arc::new(tools), options), gate))
    }

    /// Opens the history database, by default `sintra.db` beside the configuration.
    pub fn history(&self, db: Option<PathBuf>) -> anyhow::Result<Arc<SqliteHistory>> {
        let path = db.unwrap_or_else(|| SqliteHistory::beside(self.store.path()));
        let messages = self.store.get().agent.history_messages;
        let history = SqliteHistory::open(&path, HISTORY_SESSIONS, messages)
            .map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        Ok(Arc::new(history))
    }
}

/// The ChatGPT sign-in kept in `chatgpt-auth.json` beside the configuration.
pub fn chatgpt_session(config: &Path) -> anyhow::Result<Arc<ChatgptSession>> {
    install_tls_provider()?;
    let oauth = ChatgptOAuth::new().map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(Arc::new(ChatgptSession::new(
        ChatgptAuthStore::beside(config),
        oauth,
    )))
}

/// reqwest is built without a crypto provider so aws-lc-rs stays out of the
/// aarch64 build (ADR 0006); ring is installed here instead. rustls 0.23.48
/// deprecates it for lacking post-quantum key exchange, which ADR 0006 accepts.
fn install_tls_provider() -> anyhow::Result<()> {
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    // A second call in one process finds it installed, which is fine.
    let _ = provider.install_default();
    Ok(())
}
