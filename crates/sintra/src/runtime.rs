//! Wires the configuration, keys, LLM chain and agent that every command shares.

use anyhow::Context;
use sintra_agent::{Agent, AgentOptions};
use sintra_config::{ConfigStore, SecretStore};
use sintra_identity::{AclPolicy, ToolGate};
use sintra_llm::{LiveChain, ProviderFactory};
use sintra_tools::{ToolRegistry, register_builtin};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Until `acl.toml` is wired in, only the owner reaches the agent: the dashboard
/// signs in with the gateway token and the CLI runs on the host.
const OWNER_POLICY: &str = "[[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n";

/// Shared services of a running Sintra.
pub struct Runtime {
    pub store: Arc<ConfigStore>,
    pub secrets: Arc<SecretStore>,
    pub chain: Arc<LiveChain>,
}

impl Runtime {
    /// Loads the configuration and the secrets file (by default beside it).
    pub fn load(config: &Path, secrets: Option<PathBuf>) -> anyhow::Result<Self> {
        install_tls_provider()?;
        let store = Arc::new(ConfigStore::load(config)?);
        let secrets_path = secrets.unwrap_or_else(|| SecretStore::beside(config));
        let secrets = Arc::new(SecretStore::load(&secrets_path)?);
        let factory = ProviderFactory::new(secrets.clone())
            .map_err(|e| anyhow::anyhow!("cannot create the HTTP client: {e:?}"))?;
        let chain = Arc::new(LiveChain::new(store.clone(), factory));
        Ok(Self {
            store,
            secrets,
            chain,
        })
    }

    /// The agent with the built-in tools behind the owner policy.
    pub fn agent(&self) -> anyhow::Result<Agent> {
        let policy = AclPolicy::from_toml(OWNER_POLICY).context("built-in policy")?;
        let mut tools = ToolRegistry::new(ToolGate::new(policy));
        register_builtin(&mut tools);
        Ok(Agent::new(Arc::new(tools), AgentOptions::default()))
    }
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
