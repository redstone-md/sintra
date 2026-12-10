//! The supervisor against fake adapters and a temporary configuration.

use super::FakeFactory;
use crate::{
    ChannelHost, ChannelRegistry, ChannelState, ChannelStatusBoard, ChannelSupervisor,
    CommandService,
};
use sintra_agent::{Agent, AgentOptions, SessionStore};
use sintra_channels::ChannelFactory;
use sintra_config::{ChannelKind, ConfigStore, SecretName, SecretStore};
use sintra_identity::{Directory, ToolGate};
use sintra_llm::ProviderChain;
use sintra_shared::ChannelId;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

const CONFIG: &str = "[[llm.providers]]\nname = \"x\"\nkind = \"openai-compatible\"\n\
                      base_url = \"http://127.0.0.1:9\"\nmodel = \"m\"\n\
                      [channels.telegram]\nenabled = true\n[channels.discord]\nenabled = true\n";

struct NoChain;

impl crate::ChainSource for NoChain {
    fn current(&self) -> Arc<ProviderChain> {
        Arc::new(ProviderChain::new(Vec::new()))
    }
}

struct Rig {
    _dir: tempfile::TempDir,
    config: Arc<ConfigStore>,
    secrets: Arc<SecretStore>,
    factory: Arc<FakeFactory>,
    registry: Arc<ChannelRegistry>,
    board: Arc<ChannelStatusBoard>,
    supervisor: ChannelSupervisor,
}

fn rig() -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sintra.toml");
    std::fs::write(&path, CONFIG).unwrap();
    let config = Arc::new(ConfigStore::load(&path).unwrap());
    let secrets = Arc::new(SecretStore::load(&SecretStore::beside(&path)).unwrap());
    let factory = Arc::new(FakeFactory {
        built: Default::default(),
        creates: Default::default(),
    });
    let registry = Arc::new(ChannelRegistry::new());
    let board = Arc::new(ChannelStatusBoard::new());
    let agent = Agent::new(
        Arc::new(sintra_tools::ToolRegistry::new(ToolGate::default())),
        AgentOptions::default(),
    );
    let history = Arc::new(SessionStore::new(1, 1));
    let commands = CommandService::new(agent, Arc::new(NoChain), history, ToolGate::default());
    let host = ChannelHost::new(Arc::new(commands), Directory::new(), registry.clone());
    let supervisor = ChannelSupervisor::new(
        config.clone(),
        secrets.clone(),
        vec![factory.clone() as Arc<dyn ChannelFactory>],
        Arc::new(host),
        registry.clone(),
        board.clone(),
    );
    Rig {
        _dir: dir,
        config,
        secrets,
        factory,
        registry,
        board,
        supervisor,
    }
}

fn telegram_token() -> SecretName {
    SecretName::parse(ChannelKind::Telegram.token_name()).unwrap()
}

#[tokio::test]
async fn shutdown_does_not_wait_for_a_stalled_start() {
    let r = rig();
    r.secrets.set(&telegram_token(), "slow").unwrap();
    let shutdown = tokio::time::sleep(Duration::from_millis(100));
    let run = tokio::time::timeout(Duration::from_secs(5), r.supervisor.run(shutdown));
    assert!(
        run.await.is_ok(),
        "the start's 30 s timeout held up shutdown"
    );
}

#[tokio::test]
async fn adapters_follow_the_switch_and_the_token() {
    let Rig {
        config,
        secrets,
        factory,
        registry,
        board,
        supervisor,
        _dir: _keep,
    } = rig();
    let telegram = ChannelId::new("telegram");
    let token = telegram_token();
    let state = |kind| board.get(kind).unwrap().state;

    supervisor.reconcile().await;
    assert_eq!(state(ChannelKind::Telegram), ChannelState::MissingToken);

    secrets.set(&token, "one").unwrap();
    supervisor.reconcile().await;
    assert_eq!(state(ChannelKind::Telegram), ChannelState::Connected);
    assert!(registry.get(&telegram).is_some());
    supervisor.reconcile().await;
    assert_eq!(
        factory.creates.load(Ordering::SeqCst),
        1,
        "unchanged token keeps it running"
    );

    secrets.set(&token, "bad-secret").unwrap();
    supervisor.reconcile().await;
    let first = factory.built.lock().unwrap()[0].clone();
    assert!(
        first.stopped.load(Ordering::SeqCst),
        "the old adapter is stopped"
    );
    let status = board.get(ChannelKind::Telegram).unwrap();
    assert_eq!(status.state, ChannelState::Error);
    let detail = status.detail.unwrap();
    assert!(
        !detail.contains("bad-secret"),
        "the token never reaches the status: {detail}"
    );

    assert_eq!(state(ChannelKind::Discord), ChannelState::MissingToken);
    let discord_token = SecretName::parse(ChannelKind::Discord.token_name()).unwrap();
    secrets.set(&discord_token, "d").unwrap();
    supervisor.reconcile().await;
    let discord = board.get(ChannelKind::Discord).unwrap();
    assert_eq!(
        discord.state,
        ChannelState::Error,
        "no discord factory was registered"
    );

    secrets.set(&token, "two").unwrap();
    let mut off = (*config.get()).clone();
    off.channels.telegram.enabled = false;
    config.replace(off).unwrap();
    supervisor.reconcile().await;
    assert_eq!(state(ChannelKind::Telegram), ChannelState::Disabled);
    assert!(registry.get(&telegram).is_none());
}
