//! Channel turns against a scripted provider and a fake channel.

use super::{FakeChannel, message};
use crate::{ChainSource, ChannelHost, ChannelRegistry};
use sintra_agent::{Agent, AgentOptions, HistoryStore, SessionStore};
use sintra_channels::InboundSink;
use sintra_identity::{Acl, ToolGate};
use sintra_llm::{Completion, CompletionRequest, Provider, ProviderChain, ProviderError};
use std::sync::Arc;
use std::time::Duration;

/// Answers after a short delay with the number of messages it was sent, or fails.
struct Scripted {
    fail: bool,
}

#[async_trait::async_trait]
impl Provider for Scripted {
    fn name(&self) -> &str {
        "scripted"
    }

    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        tokio::time::sleep(Duration::from_millis(20)).await;
        if self.fail {
            return Err(ProviderError::RateLimited);
        }
        Ok(Completion {
            text: format!("seen {}", request.messages.len()),
            ..Completion::default()
        })
    }
}

struct Fixed(Arc<ProviderChain>);

impl ChainSource for Fixed {
    fn current(&self) -> Arc<ProviderChain> {
        self.0.clone()
    }
}

const ACL: &str = "[[people]]\nid = \"alex\"\nroles = [\"owner\"]\naccounts = [\"telegram:1\"]\n\
                   [[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n";

struct Setup {
    host: ChannelHost,
    channel: Arc<FakeChannel>,
    history: Arc<SessionStore>,
}

fn setup(fail: bool) -> Setup {
    let acl = Acl::from_toml(ACL).unwrap();
    let tools = sintra_tools::ToolRegistry::new(ToolGate::new(acl.policy));
    let agent = Agent::new(Arc::new(tools), AgentOptions::default());
    let chain = ProviderChain::new(vec![Arc::new(Scripted { fail }) as Arc<dyn Provider>]);
    let channels = Arc::new(ChannelRegistry::new());
    let channel = FakeChannel::new("telegram");
    channels.insert(channel.clone());
    let history = Arc::new(SessionStore::new(8, 40));
    let host = ChannelHost::new(
        agent,
        Arc::new(Fixed(Arc::new(chain))),
        acl.directory,
        history.clone(),
        channels,
    );
    Setup {
        host,
        channel,
        history,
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

#[tokio::test(flavor = "multi_thread")]
async fn turns_of_one_conversation_run_one_at_a_time() {
    let s = setup(false);
    s.host.push(message("1", "100", "one")).await;
    s.host.push(message("1", "100", "two")).await;
    let mut texts = s.channel.wait_for(2).await;
    texts.sort();
    // Run in parallel, both turns would see only the system prompt and their message.
    assert_eq!(texts, ["seen 2", "seen 4"]);
}
