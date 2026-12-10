//! One configured server: its session, tools and retry state.

use crate::application::tool::McpTool;
use crate::domain::error::McpError;
use crate::domain::status::{ServerState, ServerStatus, ToolInfo};
use crate::infrastructure::transport::{Session, connect};
use backon::{BackoffBuilder, ExponentialBuilder};
use rmcp::model::{CallToolRequestParams, CallToolResult};
use sintra_config::{McpServerConfig, SecretStore};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// A server entry and its live state. Connects on demand, at most one
/// attempt at a time, and waits out an exponential backoff after failures.
pub struct ServerHandle {
    config: McpServerConfig,
    base_dir: PathBuf,
    secrets: Arc<SecretStore>,
    generation: Arc<AtomicU64>,
    inner: Mutex<Inner>,
    connecting: tokio::sync::Mutex<()>,
}

struct Inner {
    session: Option<Arc<Session>>,
    listed: Vec<ToolInfo>,
    tools: Vec<Arc<McpTool>>,
    state: ServerState,
    last_error: Option<String>,
    failures: u32,
    retry_at: Option<Instant>,
}

impl ServerHandle {
    /// A handle that has not connected yet. `generation` is bumped whenever
    /// the server's tool list changes, so search indexes know to rebuild.
    pub fn new(
        config: McpServerConfig,
        base_dir: PathBuf,
        secrets: Arc<SecretStore>,
        generation: Arc<AtomicU64>,
    ) -> Arc<Self> {
        let state = if config.enabled {
            ServerState::Idle
        } else {
            ServerState::Disabled
        };
        Arc::new(Self {
            config,
            base_dir,
            secrets,
            generation,
            inner: Mutex::new(Inner {
                session: None,
                listed: Vec::new(),
                tools: Vec::new(),
                state,
                last_error: None,
                failures: 0,
                retry_at: None,
            }),
            connecting: tokio::sync::Mutex::new(()),
        })
    }

    /// The entry this handle was made from.
    pub fn config(&self) -> &McpServerConfig {
        &self.config
    }

    /// Time allowed for connecting and for one call.
    pub fn timeout(&self) -> Duration {
        Duration::from_secs(self.config.timeout_secs.into())
    }

    /// Switched-on tools of the open or last session.
    pub fn tools(&self) -> Vec<Arc<McpTool>> {
        self.lock().tools.clone()
    }

    /// Every tool the server listed, switched on or not.
    pub fn listed(&self) -> Vec<ToolInfo> {
        self.lock().listed.clone()
    }

    /// Status for `/status` and the dashboard.
    pub fn status(&self) -> ServerStatus {
        let inner = self.lock();
        let now = Instant::now();
        ServerStatus {
            name: self.config.name.clone(),
            transport: if self.config.url.is_some() {
                "http"
            } else {
                "stdio"
            },
            state: inner.state,
            hidden: self.config.is_hidden(),
            deferred: self.config.deferred,
            tools: inner.listed.len(),
            last_error: inner.last_error.clone(),
            retry_in_secs: inner
                .retry_at
                .filter(|at| *at > now)
                .map(|at| (at - now).as_secs().max(1)),
        }
    }

    /// Whether a keeper should connect now: switched on, not deferred (or
    /// used before), not open and past its backoff.
    pub fn wants_connection(&self) -> bool {
        let mut inner = self.lock();
        Self::drop_if_closed(&mut inner, &self.config.name);
        let used = !self.config.deferred || inner.state != ServerState::Idle;
        self.config.enabled
            && used
            && inner.session.is_none()
            && inner.retry_at.is_none_or(|at| at <= Instant::now())
    }

    /// The open session, connecting first when there is none.
    pub async fn session(self: &Arc<Self>) -> Result<Arc<Session>, McpError> {
        if !self.config.enabled {
            return Err(McpError::Disabled);
        }
        if let Some(session) = self.open_session() {
            return Ok(session);
        }
        let _one_at_a_time = self.connecting.lock().await;
        if let Some(session) = self.open_session() {
            return Ok(session);
        }
        {
            let mut inner = self.lock();
            if let Some(at) = inner.retry_at.filter(|at| *at > Instant::now()) {
                return Err(McpError::Backoff {
                    retry_in: at - Instant::now(),
                    last_error: inner.last_error.clone().unwrap_or_default(),
                });
            }
            inner.state = ServerState::Connecting;
        }
        match self.open().await {
            Ok(session) => Ok(session),
            Err(error) => {
                self.fail(&error.to_string());
                Err(error)
            }
        }
    }

    /// Calls the server's tool `original` with `arguments`.
    pub async fn call(
        self: &Arc<Self>,
        original: &str,
        arguments: serde_json::Map<String, serde_json::Value>,
    ) -> Result<CallToolResult, McpError> {
        let session = self.session().await?;
        let params = CallToolRequestParams::new(original.to_owned()).with_arguments(arguments);
        let timeout = self.timeout();
        match tokio::time::timeout(timeout, session.call_tool(params)).await {
            Err(_) => Err(McpError::Timeout(timeout)),
            Ok(Ok(result)) => Ok(result),
            Ok(Err(error)) => {
                let error = error.to_string();
                if session.is_closed() {
                    self.fail(&format!("session closed: {error}"));
                }
                Err(McpError::Call(error))
            }
        }
    }

    /// Closes the session; the handle is being replaced or removed.
    pub fn shutdown(&self) {
        let mut inner = self.lock();
        inner.session = None;
        inner.state = ServerState::Disabled;
    }

    async fn open(self: &Arc<Self>) -> Result<Arc<Session>, McpError> {
        let timeout = self.timeout();
        let connecting = connect(&self.config, &self.base_dir, &self.secrets);
        let session = tokio::time::timeout(timeout, connecting)
            .await
            .map_err(|_| McpError::Timeout(timeout))??;
        let tools = tokio::time::timeout(timeout, session.list_all_tools())
            .await
            .map_err(|_| McpError::Timeout(timeout))?
            .map_err(|e| McpError::Connect(format!("cannot list tools: {e}")))?;
        let session = Arc::new(session);
        let built = McpTool::build_all(self, &tools);
        let mut inner = self.lock();
        inner.listed = built.iter().map(|(info, _)| info.clone()).collect();
        inner.tools = built.into_iter().filter_map(|(_, tool)| tool).collect();
        inner.session = Some(session.clone());
        inner.state = ServerState::Connected;
        inner.last_error = None;
        inner.failures = 0;
        inner.retry_at = None;
        self.generation.fetch_add(1, Ordering::Relaxed);
        tracing::info!(server = %self.config.name, tools = inner.listed.len(), "mcp server connected");
        Ok(session)
    }

    fn open_session(&self) -> Option<Arc<Session>> {
        let mut inner = self.lock();
        Self::drop_if_closed(&mut inner, &self.config.name);
        inner.session.clone()
    }

    fn drop_if_closed(inner: &mut Inner, name: &str) {
        if inner.session.as_ref().is_some_and(|s| s.is_closed()) {
            tracing::warn!(server = %name, "mcp session dropped, reconnecting with backoff");
            inner.session = None;
            inner.state = ServerState::Error;
            inner.last_error = Some("the session closed".into());
            inner.failures += 1;
            inner.retry_at = Some(Instant::now() + backoff(inner.failures));
        }
    }

    fn fail(&self, error: &str) {
        let mut inner = self.lock();
        inner.session = None;
        inner.state = ServerState::Error;
        inner.last_error = Some(error.to_owned());
        inner.failures += 1;
        let delay = backoff(inner.failures);
        inner.retry_at = Some(Instant::now() + delay);
        tracing::warn!(
            server = %self.config.name,
            %error,
            retry_in_secs = delay.as_secs(),
            "mcp server unavailable"
        );
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Delay after the `failures`-th failure in a row: 2 s doubling to 5 min,
/// with jitter so several servers do not retry in step.
fn backoff(failures: u32) -> Duration {
    let mut delays = ExponentialBuilder::new()
        .with_min_delay(Duration::from_secs(2))
        .with_max_delay(Duration::from_secs(300))
        .with_factor(2.0)
        .with_jitter()
        .without_max_times()
        .build();
    let index = usize::try_from(failures.saturating_sub(1)).unwrap_or(usize::MAX);
    delays
        .nth(index.min(16))
        .unwrap_or(Duration::from_secs(300))
}
