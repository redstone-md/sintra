//! `/mcp`: the MCP servers, their status and tools, edited in `[mcp]`.

use crate::application::config::save_error;
use crate::domain::error::GatewayError;
use crate::domain::extensions::{McpDto, McpServerDto, SecretRefDto};
use sintra_config::{ConfigStore, McpServerConfig, SecretStore};
use sintra_mcp::{McpManager, ProbeReport, ServerState, ServerStatus, probe};
use std::sync::Arc;

/// Lists, saves, removes and tests MCP servers.
pub struct McpService {
    store: Arc<ConfigStore>,
    manager: Arc<McpManager>,
    secrets: Arc<SecretStore>,
}

impl McpService {
    /// Creates the service.
    pub fn new(
        store: Arc<ConfigStore>,
        manager: Arc<McpManager>,
        secrets: Arc<SecretStore>,
    ) -> Self {
        Self {
            store,
            manager,
            secrets,
        }
    }

    /// The servers with status and tools.
    pub fn view(&self) -> McpDto {
        let config = self.manager.config();
        let servers = config
            .servers
            .iter()
            .map(|entry| self.server(entry))
            .collect();
        McpDto {
            promote_turns: config.promote_turns,
            search_results: config.search_results,
            servers,
        }
    }

    /// Adds or replaces server `name` with `entry`; a different
    /// `entry.name` renames it.
    pub fn save(&self, name: &str, entry: McpServerConfig) -> Result<McpDto, GatewayError> {
        let mut config = (*self.store.get()).clone();
        if entry.name != name && config.mcp.server(&entry.name).is_some() {
            return Err(GatewayError::InvalidConfig(format!(
                "mcp server {} already exists",
                entry.name
            )));
        }
        match config.mcp.servers.iter_mut().find(|s| s.name == name) {
            Some(slot) => *slot = entry,
            None => config.mcp.servers.push(entry),
        }
        self.store.replace(config).map_err(save_error)?;
        self.manager.sync();
        Ok(self.view())
    }

    /// Removes server `name`.
    pub fn remove(&self, name: &str) -> Result<(), GatewayError> {
        let mut config = (*self.store.get()).clone();
        if !config.mcp.remove(name) {
            return Err(GatewayError::NotFound(format!(
                "no mcp server named {name}"
            )));
        }
        self.store.replace(config).map_err(save_error)?;
        self.manager.sync();
        Ok(())
    }

    /// Connects to `entry` once and lists its tools.
    pub async fn test(&self, entry: McpServerConfig) -> Result<ProbeReport, GatewayError> {
        entry.validate().map_err(GatewayError::InvalidConfig)?;
        let secrets = self.manager.secrets().clone();
        Ok(probe(entry, self.manager.base_dir(), secrets).await)
    }

    fn server(&self, entry: &McpServerConfig) -> McpServerDto {
        let handle = self.manager.handle(&entry.name);
        let status = handle
            .as_ref()
            .map_or_else(|| pending(entry), |h| h.status());
        McpServerDto {
            config: entry.clone(),
            status,
            tools: handle.map(|h| h.listed()).unwrap_or_default(),
            secrets: entry
                .secret_names()
                .into_iter()
                .map(|name| SecretRefDto {
                    source: self.secrets.source(&name),
                    name,
                })
                .collect(),
        }
    }
}

/// Status of an entry the manager has not picked up yet.
fn pending(entry: &McpServerConfig) -> ServerStatus {
    ServerStatus {
        name: entry.name.clone(),
        transport: if entry.url.is_some() { "http" } else { "stdio" },
        state: if entry.enabled {
            ServerState::Idle
        } else {
            ServerState::Disabled
        },
        hidden: entry.is_hidden(),
        deferred: entry.deferred,
        tools: 0,
        last_error: None,
        retry_in_secs: None,
    }
}
