//! Wires the configuration, keys, access policy, LLM chain and agent that every
//! command shares.

use crate::extensions::Extensions;
use crate::model_limits::ConfiguredLimits;
use crate::soundpad::Sounds;
use sintra_agent::{Agent, AgentOptions, ContextOptions, SqliteHistory};
use sintra_browser::{BrowserService, BrowserSettings};
use sintra_catalog::{ModelCatalog, ModelsDev};
use sintra_config::{ChatgptAuthStore, ConfigStore, SecretStore};
use sintra_host::ExpressivePrompt;
use sintra_identity::{Acl, ToolGate};
use sintra_lichess::Lichess;
use sintra_llm::{ChatgptOAuth, ChatgptSession, LiveChain, ProviderFactory};
use sintra_memory::{MemoryPrompt, MemoryService, SharedContext};
use sintra_scheduler::{Scheduler, Watcher};
use sintra_shared::StateStore;
use sintra_tools::{
    Everyday, PublicAddressGuard, ToolRegistry, register_browser, register_builtin,
    register_everyday, register_lichess, register_memory, register_recording, register_schedule,
    register_sound, register_voice, register_watch,
};
use sintra_voice::VoiceControl;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Conversations kept per namespace (`dashboard`, `cli`, each channel); older
/// ones are pruned.
const HISTORY_SESSIONS: usize = 500;

/// Long-term memory and the log behind the shared context, both in
/// `sintra.db`.
pub struct Memory {
    pub service: Arc<MemoryService>,
    pub shared: Arc<SharedContext>,
}

/// Shared services of a running Sintra.
pub struct Runtime {
    pub store: Arc<ConfigStore>,
    pub secrets: Arc<SecretStore>,
    pub chain: Arc<LiveChain>,
    pub chatgpt: Arc<ChatgptSession>,
    pub acl: Acl,
    /// The gate every tool call and command passes. One instance, so a save
    /// of `acl.toml` from the dashboard reaches all of them.
    pub gate: ToolGate,
    /// Where `acl.toml` is read from and the dashboard saves it.
    pub acl_path: PathBuf,
    pub extensions: Extensions,
    /// models.dev, for the dashboard's model lists and the agent's context
    /// windows.
    pub catalog: Arc<ModelCatalog>,
    /// The soundpad, its tones and its internet sources.
    pub sounds: Sounds,
    /// Voice-room recordings, unless `[recording] enabled` is off.
    pub recordings: Option<sintra_recording::RecordingLibrary>,
    /// The built-in browser when `[browser] enabled`; it starts Chrome or
    /// Firefox on first use.
    pub browser: Option<Arc<BrowserService>>,
    /// Lichess through the Bot API when `[lichess] enabled`.
    pub lichess: Option<Arc<Lichess>>,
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
        let gate = ToolGate::new(acl.policy.clone());
        let extensions = Extensions::load(&store, &secrets)?;
        let catalog = Arc::new(ModelCatalog::new(
            Box::new(ModelsDev::new()?),
            ModelCatalog::DEFAULT_TTL,
        ));
        let sounds = crate::soundpad::sounds(&store.get(), config, secrets.clone())?;
        let browser = browser(&store);
        let recordings = crate::recording::library(&store.get(), config);
        let lichess = crate::lichess::service(&store, secrets.clone(), acl.directory.clone())?;
        Ok(Self {
            store,
            secrets,
            chain,
            chatgpt,
            acl,
            gate,
            acl_path,
            extensions,
            catalog,
            sounds,
            recordings,
            browser,
            lichess,
        })
    }

    /// The agent with the built-in, MCP and skill tools behind the access
    /// policy, limited by `[agent]` and `[tools]` as configured at start.
    /// Notes and lists are kept in `state`; `memory` holds facts and
    /// profiles per person and their recent messages.
    pub fn agent(&self, state: Arc<dyn StateStore>, memory: &Memory) -> anyhow::Result<Agent> {
        self.agent_with(None, None, None, state, memory)
    }

    /// The agent, with the music and voice tools when `voice` is set, the
    /// timer, reminder and message tools when `scheduler` is and the watch
    /// tools when `watcher` is.
    pub fn agent_with(
        &self,
        voice: Option<Arc<dyn VoiceControl>>,
        scheduler: Option<Arc<Scheduler>>,
        watcher: Option<Arc<Watcher>>,
        state: Arc<dyn StateStore>,
        memory: &Memory,
    ) -> anyhow::Result<Agent> {
        let shared = memory.shared.clone();
        let memory = memory.service.clone();
        // `[memory] enabled` applies at start, like `[tools] groups`.
        let remembers = self.store.get().memory.enabled;
        let gate = self.gate.clone();
        let mut tools = ToolRegistry::new(gate.clone());
        register_builtin(&mut tools);
        let everyday = Everyday {
            config: self.store.clone(),
            secrets: self.secrets.clone(),
            state: Some(state.clone()),
            memory: remembers.then(|| memory.clone()),
        };
        register_everyday(&mut tools, everyday)
            .map_err(|e| anyhow::anyhow!("cannot set up the tools: {}", e.message()))?;
        let skills = self.extensions.active_skills(state);
        self.extensions.register(&mut tools, &skills);
        register_sound(&mut tools, self.sounds.fetcher.clone(), voice.clone());
        if let Some(voice) = voice {
            if let Some(recordings) = &self.recordings {
                register_recording(&mut tools, recordings.clone(), voice.clone());
            }
            register_voice(&mut tools, voice);
        }
        if let Some(scheduler) = scheduler {
            register_schedule(&mut tools, scheduler);
        }
        if let Some(browser) = &self.browser {
            register_browser(&mut tools, browser.clone());
        }
        if let Some(lichess) = &self.lichess {
            register_lichess(&mut tools, lichess.clone());
        }
        if let Some(watcher) = watcher {
            register_watch(&mut tools, watcher, self.browser.clone());
        }
        if remembers {
            register_memory(&mut tools, memory.clone());
        }
        let config = self.store.get().agent.clone();
        let options = AgentOptions {
            max_tool_rounds: config.max_tool_rounds,
            context: ContextOptions {
                budget_tokens: config.context_budget.tokens(),
                window_percent: config.context_percent,
                default_window: config.default_context_window,
                soft_percent: config.soft_compact_percent,
                max_messages: config.history_messages,
            },
            summary_keep_messages: config.summary_keep_messages,
            ..AgentOptions::default()
        };
        let limits = ConfiguredLimits::new(self.store.clone(), self.catalog.clone());
        // The persona applies even with memory off; the prompt reads
        // `[memory] enabled` itself.
        let agent = Agent::new(Arc::new(tools), options)
            .with_section(Arc::new(ExpressivePrompt::new(
                self.store.clone(),
                self.sounds.bank.clone(),
            )))
            .with_model_limits(Arc::new(limits))
            .with_turn_context(Arc::new(MemoryPrompt::new(memory)))
            .with_turn_context(shared);
        Ok(self
            .extensions
            .extend(agent, gate, skills, config.active_skills_chars))
    }

    /// Long-term memory and the shared-context log in `history`'s
    /// database. A person whose profile sets no time zone gets
    /// `people[].timezone` from `acl.toml`.
    pub fn memory(&self, history: &SqliteHistory) -> Memory {
        let directory = self.acl.directory.clone();
        let service = MemoryService::new(Arc::new(history.memory()), self.store.clone())
            .with_timezone_fallback(Arc::new(move |person| {
                directory.person(person).and_then(|p| p.timezone)
            }));
        Memory {
            service: Arc::new(service),
            shared: Arc::new(SharedContext::new(
                Arc::new(history.recent()),
                self.store.clone(),
            )),
        }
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

/// The browser service of `[browser]`, with its profile beside the
/// configuration by default and the public-address guard of `web.fetch`.
fn browser(store: &ConfigStore) -> Option<Arc<BrowserService>> {
    let config = store.get().browser.clone();
    if !config.enabled {
        return None;
    }
    let dir = store.path().parent().unwrap_or(Path::new("."));
    let settings = BrowserSettings::new(config, dir);
    tracing::info!(
        engine = settings.config.engine.as_str(),
        profile = %settings.profile_dir.display(),
        "built-in browser configured"
    );
    Some(BrowserService::new(settings, Arc::new(PublicAddressGuard)))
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
