//! Connects to a server entry once and reports what it offers.

use crate::application::server::ServerHandle;
use crate::domain::status::ToolInfo;
use serde::Serialize;
use sintra_config::{McpServerConfig, SecretStore};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::time::Instant;

/// The outcome of a probe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProbeReport {
    /// The server connected and listed its tools.
    pub ok: bool,
    /// Time taken, in milliseconds.
    pub elapsed_ms: u64,
    /// The tools listed.
    pub tools: Vec<ToolInfo>,
    /// Why it failed; never holds secret values.
    pub error: Option<String>,
}

/// Starts `config` (even when it is switched off), lists its tools and
/// closes it again. Used by `sintra mcp test` and the dashboard.
pub async fn probe(
    mut config: McpServerConfig,
    base_dir: &Path,
    secrets: Arc<SecretStore>,
) -> ProbeReport {
    config.enabled = true;
    let started = Instant::now();
    let handle = ServerHandle::new(
        config,
        base_dir.to_path_buf(),
        secrets,
        Arc::new(AtomicU64::new(0)),
    );
    let result = handle.session().await;
    let report = ProbeReport {
        ok: result.is_ok(),
        elapsed_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        tools: handle.listed(),
        error: result.err().map(|e| e.to_string()),
    };
    handle.shutdown();
    report
}
