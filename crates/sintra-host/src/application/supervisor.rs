//! Keeps the running channel adapters in step with `[channels]` and the tokens.

use crate::application::registry::ChannelRegistry;
use crate::application::status_board::ChannelStatusBoard;
use crate::domain::status::ChannelState;
use sintra_channels::{Channel, ChannelFactory, ChannelSettings, InboundSink};
use sintra_config::{ChannelKind, ConfigStore, SecretStore};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// Longest wait for an adapter to connect or disconnect.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// Pause before starting a channel again after it failed with the same token.
const RETRY_AFTER: Duration = Duration::from_secs(30);

struct Running {
    channel: Arc<dyn Channel>,
    fingerprint: u64,
}

#[derive(Default)]
struct Slots {
    running: HashMap<ChannelKind, Running>,
    failed: HashMap<ChannelKind, (u64, Instant)>,
}

/// Starts a channel when it is enabled and its token is set, stops it when it
/// is disabled or the token is removed, and restarts it when the token or
/// the assistant's names change. Tokens are compared by hash and never logged.
pub struct ChannelSupervisor {
    config: Arc<ConfigStore>,
    secrets: Arc<SecretStore>,
    factories: HashMap<&'static str, Arc<dyn ChannelFactory>>,
    sink: Arc<dyn InboundSink>,
    channels: Arc<ChannelRegistry>,
    board: Arc<ChannelStatusBoard>,
    slots: Mutex<Slots>,
}

impl ChannelSupervisor {
    /// How often [`run`](Self::run) reconciles.
    pub const INTERVAL: Duration = Duration::from_secs(5);

    /// Creates the supervisor. `factories` holds one factory per adapter
    /// compiled into the binary; an enabled channel without one reports an error.
    pub fn new(
        config: Arc<ConfigStore>,
        secrets: Arc<SecretStore>,
        factories: Vec<Arc<dyn ChannelFactory>>,
        sink: Arc<dyn InboundSink>,
        channels: Arc<ChannelRegistry>,
        board: Arc<ChannelStatusBoard>,
    ) -> Self {
        Self {
            config,
            secrets,
            factories: factories.into_iter().map(|f| (f.id(), f)).collect(),
            sink,
            channels,
            board,
            slots: Mutex::new(Slots::default()),
        }
    }

    /// Reconciles now and every [`INTERVAL`](Self::INTERVAL) until `shutdown`
    /// completes, then stops every adapter.
    pub async fn run(&self, shutdown: impl std::future::Future<Output = ()>) {
        tokio::pin!(shutdown);
        let mut tick = tokio::time::interval(Self::INTERVAL);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                // A reconcile can wait on a slow platform; shutdown must not.
                // Dropping it releases the slots, so `stop_all` still runs.
                _ = tick.tick() => tokio::select! {
                    () = self.reconcile() => {}
                    () = &mut shutdown => break,
                },
                () = &mut shutdown => break,
            }
        }
        self.stop_all().await;
    }

    /// Brings every channel to the state the configuration and tokens ask for.
    pub async fn reconcile(&self) {
        let config = self.config.get();
        let settings = ChannelSettings {
            names: config.voice.names.clone(),
        };
        let mut slots = self.slots.lock().await;
        for kind in ChannelKind::ALL {
            let enabled = config.channels.enabled(kind);
            self.reconcile_one(&mut slots, kind, enabled, &settings)
                .await;
        }
    }

    /// Stops every running adapter.
    pub async fn stop_all(&self) {
        let mut slots = self.slots.lock().await;
        for kind in ChannelKind::ALL {
            self.stop(&mut slots, kind).await;
        }
    }

    async fn reconcile_one(
        &self,
        slots: &mut Slots,
        kind: ChannelKind,
        enabled: bool,
        settings: &ChannelSettings,
    ) {
        if !enabled {
            self.stop(slots, kind).await;
            slots.failed.remove(&kind);
            return self.board.set(kind, false, ChannelState::Disabled, None);
        }
        let Some(token) = self.secrets.get(kind.token_name()) else {
            self.stop(slots, kind).await;
            slots.failed.remove(&kind);
            return self.board.set(kind, true, ChannelState::MissingToken, None);
        };
        let fingerprint = fingerprint(&token, settings);
        if let Some(running) = slots.running.get(&kind) {
            if running.fingerprint == fingerprint {
                if let Some(reason) = running.channel.failure() {
                    self.stop(slots, kind).await;
                    self.fail(slots, kind, fingerprint, &token, reason);
                }
                return;
            }
            tracing::info!(channel = kind.id(), "token or names changed, restarting");
            self.stop(slots, kind).await;
        }
        if let Some((failed_for, at)) = slots.failed.get(&kind)
            && *failed_for == fingerprint
            && at.elapsed() < RETRY_AFTER
        {
            return;
        }
        self.start(slots, kind, &token, fingerprint, settings).await;
    }

    async fn start(
        &self,
        slots: &mut Slots,
        kind: ChannelKind,
        token: &str,
        fingerprint: u64,
        settings: &ChannelSettings,
    ) {
        let Some(factory) = self.factories.get(kind.id()) else {
            let reason = format!("this build has no {} adapter", kind.id());
            return self.fail(slots, kind, fingerprint, token, reason);
        };
        self.board.set(kind, true, ChannelState::Starting, None);
        let channel = match factory.create(token, settings) {
            Ok(channel) => channel,
            Err(error) => {
                return self.fail(slots, kind, fingerprint, token, error.message().to_owned());
            }
        };
        let started = tokio::time::timeout(CONNECT_TIMEOUT, channel.start(self.sink.clone())).await;
        let reason = match started {
            Ok(Ok(())) => {
                self.channels.insert(channel.clone());
                slots.running.insert(
                    kind,
                    Running {
                        channel,
                        fingerprint,
                    },
                );
                slots.failed.remove(&kind);
                tracing::info!(channel = kind.id(), "channel connected");
                return self.board.set(kind, true, ChannelState::Connected, None);
            }
            Ok(Err(error)) => error.message().to_owned(),
            Err(_) => "timed out while connecting".to_owned(),
        };
        if let Err(error) = channel.stop().await {
            tracing::debug!(channel = kind.id(), %error, "stop after a failed start");
        }
        self.fail(slots, kind, fingerprint, token, reason);
    }

    async fn stop(&self, slots: &mut Slots, kind: ChannelKind) {
        let Some(running) = slots.running.remove(&kind) else {
            return;
        };
        self.channels.remove(running.channel.id());
        match tokio::time::timeout(CONNECT_TIMEOUT, running.channel.stop()).await {
            Ok(Ok(())) => tracing::info!(channel = kind.id(), "channel stopped"),
            Ok(Err(error)) => tracing::warn!(channel = kind.id(), %error, "channel stop failed"),
            Err(_) => tracing::warn!(channel = kind.id(), "channel stop timed out"),
        }
    }

    fn fail(
        &self,
        slots: &mut Slots,
        kind: ChannelKind,
        fingerprint: u64,
        token: &str,
        reason: String,
    ) {
        // Adapters must keep tokens out of errors; this catches one that does not.
        let detail = reason.replace(token, "[token]");
        let repeated = self
            .board
            .get(kind)
            .is_some_and(|s| s.detail.as_deref() == Some(detail.as_str()));
        // A retry that fails the same way is not news.
        if !repeated {
            tracing::warn!(channel = kind.id(), detail = %detail, "channel failed");
        }
        slots.failed.insert(kind, (fingerprint, Instant::now()));
        self.board
            .set(kind, true, ChannelState::Error, Some(detail));
    }
}

/// Identifies what an adapter was built from without keeping the token.
fn fingerprint(token: &str, settings: &ChannelSettings) -> u64 {
    let mut hasher = DefaultHasher::new();
    token.hash(&mut hasher);
    settings.hash(&mut hasher);
    hasher.finish()
}
