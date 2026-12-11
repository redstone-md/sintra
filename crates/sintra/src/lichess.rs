//! Wires Lichess: the Bot API service of `[lichess]` with `LICHESS_TOKEN`,
//! and the runner whose turns the channel host starts like watch turns.

use async_trait::async_trait;
use sintra_config::{ConfigStore, SecretStore};
use sintra_host::{ChannelHost, ProactiveTurn};
use sintra_identity::Directory;
use sintra_lichess::{GameTurn, GameTurns, Lichess, LichessRunner};
use sintra_shared::DomainError;
use std::sync::Arc;

/// The service when `[lichess] enabled`, as configured at start.
pub fn service(
    store: &ConfigStore,
    secrets: Arc<SecretStore>,
    directory: Directory,
) -> anyhow::Result<Option<Arc<Lichess>>> {
    let config = store.get().lichess.clone();
    if !config.enabled {
        return Ok(None);
    }
    tracing::info!(server = %config.base_url, "lichess configured");
    let lichess = Lichess::new(config, secrets, directory)
        .map_err(|e| anyhow::anyhow!("cannot set up lichess: {e}"))?;
    Ok(Some(lichess))
}

/// The runner, with turns run in the conversations `host` serves.
pub fn runner(lichess: Arc<Lichess>, host: ChannelHost) -> Arc<LichessRunner> {
    LichessRunner::new(lichess, Arc::new(HostTurns(host)))
}

/// Lichess turns as proactive turns of the channel host.
struct HostTurns(ChannelHost);

#[async_trait]
impl GameTurns for HostTurns {
    async fn start(&self, turn: GameTurn) -> Result<(), DomainError> {
        self.0.start_proactive(ProactiveTurn {
            principal: turn.target.principal,
            audience: turn.target.audience,
            origin: turn.target.origin,
            sender_name: "lichess".into(),
            kind: "lichess",
            note: turn.note,
        })
    }
}
