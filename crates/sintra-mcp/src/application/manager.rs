//! Keeps one handle per configured server in step with `[mcp]`.

use crate::application::server::ServerHandle;
use crate::application::source::McpToolSource;
use crate::application::tool::McpTool;
use crate::discovery::{IndexedTool, Promotions, ToolIndex, ToolSearch};
use crate::domain::error::McpError;
use crate::domain::status::{ServerState, ServerStatus};
use sintra_config::{ConfigStore, McpConfig, SecretStore};
use sintra_tools::{Tool, ToolRegistry};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

/// How often the keeper applies configuration changes and reconnects
/// dropped servers whose backoff has passed.
const KEEPER_EVERY: Duration = Duration::from_secs(5);

/// The MCP servers of the live configuration.
pub struct McpManager {
    store: Arc<ConfigStore>,
    secrets: Arc<SecretStore>,
    base_dir: PathBuf,
    servers: RwLock<Vec<Arc<ServerHandle>>>,
    generation: Arc<AtomicU64>,
    index: ToolIndex,
    promotions: Promotions,
}

impl McpManager {
    /// Creates handles for the configured servers; nothing connects yet.
    pub fn new(store: Arc<ConfigStore>, secrets: Arc<SecretStore>) -> Result<Arc<Self>, McpError> {
        // A bare `sintra.toml` has an empty parent, which no process can use
        // as its working directory.
        let base_dir = store
            .path()
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        let manager = Arc::new(Self {
            store,
            secrets,
            base_dir,
            servers: RwLock::new(Vec::new()),
            generation: Arc::new(AtomicU64::new(0)),
            index: ToolIndex::new()?,
            promotions: Promotions::default(),
        });
        manager.sync();
        Ok(manager)
    }

    /// Adds the MCP tools and `tools.search` to `registry`.
    pub fn register(self: &Arc<Self>, registry: &mut ToolRegistry) {
        let search = ToolSearch::new(self.clone(), registry.gate().clone());
        registry.add_source(Arc::new(McpToolSource::new(self.clone(), search)));
    }

    /// Directory that relative `env_file` paths start from.
    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    /// The secrets headers and environments reference.
    pub fn secrets(&self) -> &Arc<SecretStore> {
        &self.secrets
    }

    /// Replaces the handles whose entry changed and drops removed ones, so
    /// changed servers reconnect with their new settings.
    pub fn sync(&self) {
        let config = self.store.get();
        let mut servers = self.servers.write().unwrap_or_else(PoisonError::into_inner);
        let mut next = Vec::with_capacity(config.mcp.servers.len());
        for entry in &config.mcp.servers {
            match servers.iter().find(|s| s.config() == entry) {
                Some(same) => next.push(same.clone()),
                None => next.push(ServerHandle::new(
                    entry.clone(),
                    self.base_dir.clone(),
                    self.secrets.clone(),
                    self.generation.clone(),
                )),
            }
        }
        let mut changed = next.len() != servers.len();
        for old in servers.iter() {
            if !next.iter().any(|kept| Arc::ptr_eq(kept, old)) {
                old.shutdown();
                changed = true;
            }
        }
        if changed {
            self.generation.fetch_add(1, Ordering::Relaxed);
        }
        *servers = next;
    }

    /// Starts the background task that applies configuration changes and
    /// keeps non-deferred servers connected. Needs a Tokio runtime.
    pub fn spawn_keeper(self: &Arc<Self>) -> tokio::task::JoinHandle<()> {
        let manager = self.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(KEEPER_EVERY);
            loop {
                tick.tick().await;
                manager.sync();
                for server in manager.handles() {
                    if server.wants_connection() {
                        tokio::spawn(async move {
                            let _ = server.session().await;
                        });
                    }
                }
            }
        })
    }

    /// Connects every server that should be connected now and waits for
    /// the attempts, each bounded by its timeout. For one-shot commands.
    pub async fn connect_due(&self) {
        let due = self.handles().into_iter().filter(|s| s.wants_connection());
        Self::connect_all(due).await;
    }

    /// Connects the deferred servers not used yet; `tools.search` calls this.
    pub async fn connect_deferred(&self) {
        let idle = self.handles().into_iter().filter(|s| {
            let config = s.config();
            config.enabled && config.deferred && s.status().state == ServerState::Idle
        });
        Self::connect_all(idle).await;
    }

    async fn connect_all(servers: impl Iterator<Item = Arc<ServerHandle>>) {
        let mut attempts = tokio::task::JoinSet::new();
        for server in servers {
            attempts.spawn(async move {
                let _ = server.session().await;
            });
        }
        while attempts.join_next().await.is_some() {}
    }

    /// Every server's status, in configuration order.
    pub fn status(&self) -> Vec<ServerStatus> {
        self.handles().iter().map(|s| s.status()).collect()
    }

    /// The live handles, in configuration order.
    pub fn handles(&self) -> Vec<Arc<ServerHandle>> {
        self.servers
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The handle of server `name`.
    pub fn handle(&self, name: &str) -> Option<Arc<ServerHandle>> {
        self.handles().into_iter().find(|s| s.config().name == name)
    }

    /// The current `[mcp]` section.
    pub fn config(&self) -> McpConfig {
        self.store.get().mcp.clone()
    }

    /// Promotion length in turns and the result limit of `tools.search`.
    pub(crate) fn discovery_limits(&self) -> (u8, u8) {
        let config = self.store.get();
        (config.mcp.promote_turns, config.mcp.search_results)
    }

    /// Switched-on tools of hidden servers.
    pub(crate) fn hidden_tools(&self) -> Vec<Arc<McpTool>> {
        self.handles()
            .iter()
            .filter(|s| s.config().enabled && s.config().is_hidden())
            .flat_map(|s| s.tools())
            .collect()
    }

    /// Names of the hidden tools that best match `query`.
    pub(crate) fn search(&self, query: &str, limit: usize) -> Vec<String> {
        self.index
            .refresh(self.generation.load(Ordering::Relaxed), || {
                self.hidden_tools()
                    .iter()
                    .map(|tool| {
                        let spec = tool.spec();
                        IndexedTool {
                            name: spec.name,
                            description: spec.description,
                        }
                    })
                    .collect()
            });
        self.index.search(query, limit)
    }

    /// Tools promoted per conversation.
    pub(crate) fn promotions(&self) -> &Promotions {
        &self.promotions
    }
}
