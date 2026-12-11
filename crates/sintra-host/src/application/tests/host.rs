//! Channel turns against a scripted provider and a fake channel.

use super::{FakeChannel, message};
use crate::{ChainSource, ChannelHost, ChannelRegistry, CommandService};
use sintra_agent::{Agent, AgentOptions, HistoryError, HistoryStore, SessionStore};
use sintra_identity::{Acl, ToolGate};
use sintra_llm::{Completion, CompletionRequest, Message, Provider, ProviderChain, ProviderError};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// Answers after a short delay with the number of messages it was sent, or
/// fails. A last message containing `wait` takes ten seconds, long enough to
/// be stopped.
struct Scripted {
    fail: bool,
}

#[async_trait::async_trait]
impl Provider for Scripted {
    fn name(&self) -> &str {
        "scripted"
    }

    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        let slow = request
            .messages
            .last()
            .is_some_and(|m| m.content.contains("wait"));
        let delay = if slow { 10_000 } else { 20 };
        tokio::time::sleep(Duration::from_millis(delay)).await;
        if self.fail {
            return Err(ProviderError::RateLimited);
        }
        Ok(Completion {
            text: format!("seen {}", request.messages.len()),
            ..Completion::default()
        })
    }
}

/// A second provider that answers with its name.
struct Named(&'static str);

#[async_trait::async_trait]
impl Provider for Named {
    fn name(&self) -> &str {
        self.0
    }

    async fn complete(&self, _request: &CompletionRequest) -> Result<Completion, ProviderError> {
        Ok(Completion {
            text: format!("from {}", self.0),
            ..Completion::default()
        })
    }
}

pub(super) struct Fixed(pub(super) Arc<ProviderChain>);

impl ChainSource for Fixed {
    fn current(&self) -> Arc<ProviderChain> {
        self.0.clone()
    }
}

pub(super) const ACL: &str = "[[people]]\nid = \"alex\"\nroles = [\"owner\"]\naccounts = [\"telegram:1\"]\n\
                   [[people]]\nid = \"masha\"\nroles = [\"member\"]\nlocale = \"ru\"\naccounts = [\"telegram:3\"]\n\
                   [[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n";

pub(super) struct Setup {
    pub(super) host: ChannelHost,
    pub(super) channel: Arc<FakeChannel>,
    pub(super) history: Arc<SessionStore>,
}

pub(super) fn setup(fail: bool) -> Setup {
    let history = Arc::new(SessionStore::new(8, 40));
    let (host, channel) = setup_with(ACL, fail, history.clone());
    Setup {
        host,
        channel,
        history,
    }
}

pub(super) fn setup_with(
    acl: &str,
    fail: bool,
    history: Arc<dyn HistoryStore>,
) -> (ChannelHost, Arc<FakeChannel>) {
    let acl = Acl::from_toml(acl).unwrap();
    let channels = Arc::new(ChannelRegistry::new());
    let channel = FakeChannel::new("telegram");
    channels.insert(channel.clone());
    let commands = commands(&acl, fail, history);
    let host = ChannelHost::new(Arc::new(commands), acl.directory, channels);
    (host, channel)
}

/// The command service over a scripted chain and no tools.
pub(super) fn commands(acl: &Acl, fail: bool, history: Arc<dyn HistoryStore>) -> CommandService {
    let tools = sintra_tools::ToolRegistry::new(ToolGate::new(acl.policy.clone()));
    let agent = Agent::new(Arc::new(tools), AgentOptions::default());
    let mut providers = vec![Arc::new(Scripted { fail }) as Arc<dyn Provider>];
    // A fallback would hide the failure the failing setup is for.
    if !fail {
        providers.push(Arc::new(Named("groq")));
    }
    let chain = ProviderChain::new(providers);
    CommandService::new(
        agent,
        Arc::new(Fixed(Arc::new(chain))),
        history,
        ToolGate::new(acl.policy.clone()),
    )
}

/// Fails every read and counts the saves.
#[derive(Default)]
struct Unreadable {
    saves: AtomicUsize,
}

#[async_trait::async_trait]
impl HistoryStore for Unreadable {
    async fn history(&self, _key: &str) -> Result<Vec<Message>, HistoryError> {
        Err(HistoryError::Storage("busy".into()))
    }

    async fn save(&self, _key: &str, _history: Vec<Message>) -> Result<(), HistoryError> {
        self.saves.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    async fn remove(&self, _key: &str) -> Result<(), HistoryError> {
        Ok(())
    }
}

#[tokio::test]
async fn a_listed_sender_gets_an_answer_and_strangers_are_ignored() {
    let s = setup(false);
    s.host.handle(message("1", "100", "Привет")).await;
    s.host.handle(message("2", "200", "hi")).await;
    s.host.handle(message("1", "100", &"я".repeat(4_001))).await;

    let texts = s.channel.texts();
    assert_eq!(texts[0], "seen 2", "system prompt and the message");
    assert!(texts[1].starts_with("Слишком длинное"), "{texts:?}");
    assert_eq!(texts.len(), 2, "the stranger got nothing");
    let saved = s.history.history("telegram:100").await.unwrap();
    assert_eq!(saved.len(), 2);
}

#[tokio::test]
async fn a_failed_chain_answers_with_a_localized_notice() {
    let s = setup(true);
    s.host.handle(message("1", "100", "what time is it?")).await;
    assert_eq!(
        s.channel.texts(),
        ["The language model is unavailable right now. Try again later."]
    );
    assert!(s.history.history("telegram:100").await.unwrap().is_empty());
}

#[tokio::test]
async fn an_unreadable_history_is_not_overwritten() {
    let history = Arc::new(Unreadable::default());
    let (host, channel) = setup_with(ACL, false, history.clone());
    host.handle(message("1", "100", "hi")).await;
    assert_eq!(channel.texts(), ["seen 2"], "the turn still runs");
    assert_eq!(history.saves.load(Ordering::SeqCst), 0);
}
