//! Runs agent turns for messages from chat channels.

use crate::application::lanes::ConversationLanes;
use crate::application::registry::ChannelRegistry;
use crate::domain::chain_source::ChainSource;
use crate::domain::notice::Notice;
use async_trait::async_trait;
use sintra_agent::{Agent, HistoryStore, MAX_MESSAGE_CHARS};
use sintra_channels::{InboundEvent, InboundSink};
use sintra_identity::{Assurance, Directory, Principal};
use sintra_shared::{ChannelId, ConversationId, Locale};
use sintra_tools::ToolContext;
use std::sync::Arc;
use std::time::Duration;

/// How often the typing indicator is renewed; platforms drop it after about five seconds.
const TYPING_EVERY: Duration = Duration::from_secs(4);

/// The [`InboundSink`] adapters push to. Cheap to clone.
#[derive(Clone)]
pub struct ChannelHost {
    inner: Arc<Inner>,
}

struct Inner {
    agent: Agent,
    chains: Arc<dyn ChainSource>,
    directory: Directory,
    history: Arc<dyn HistoryStore>,
    channels: Arc<ChannelRegistry>,
    lanes: ConversationLanes,
}

impl ChannelHost {
    /// Creates the host. Senders the `directory` does not resolve are ignored.
    pub fn new(
        agent: Agent,
        chains: Arc<dyn ChainSource>,
        directory: Directory,
        history: Arc<dyn HistoryStore>,
        channels: Arc<ChannelRegistry>,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                agent,
                chains,
                directory,
                history,
                channels,
                lanes: ConversationLanes::default(),
            }),
        }
    }

    /// History key of a channel conversation: `<channel>:<conversation>`.
    pub fn history_key(channel: &ChannelId, conversation: &ConversationId) -> String {
        format!("{channel}:{conversation}")
    }

    /// Handles one event to the end: resolve, run the turn, save, reply.
    /// Turns of one conversation run one at a time; later ones wait.
    pub async fn handle(&self, event: InboundEvent) {
        let inner = &self.inner;
        let message_locale = Locale::detect(&event.text);
        let Some(principal) =
            inner
                .directory
                .resolve(&event.channel, &event.sender, message_locale)
        else {
            // Only the account, so the owner can copy it into acl.toml; never the text.
            tracing::info!(
                account = %format!("{}:{}", event.channel, event.sender),
                "ignoring a message from an account acl.toml does not list"
            );
            return;
        };
        let text = event.text.trim();
        let length = text.chars().count();
        if length == 0 || length > MAX_MESSAGE_CHARS {
            let notice = if length == 0 {
                Notice::Empty
            } else {
                Notice::TooLong {
                    max_chars: MAX_MESSAGE_CHARS,
                }
            };
            self.reply(&event, notice.text(principal.locale)).await;
            return;
        }
        let key = Self::history_key(&event.channel, &event.conversation);
        let _turn = inner.lanes.enter(&key).await;
        let typing = self.show_typing(&event);
        let reply = self.run_turn(&key, principal.clone(), &event, text).await;
        typing.abort();
        let reply = reply.unwrap_or_else(|| Notice::LlmUnavailable.text(principal.locale));
        if !reply.trim().is_empty() {
            self.reply(&event, reply).await;
        }
    }

    /// The reply text, or `None` when every provider failed.
    async fn run_turn(
        &self,
        key: &str,
        principal: Principal,
        event: &InboundEvent,
        text: &str,
    ) -> Option<String> {
        let inner = &self.inner;
        let (mut history, loaded) = match inner.history.history(key).await {
            Ok(history) => (history, true),
            Err(error) => {
                tracing::warn!(%key, %error, "starting without history");
                (Vec::new(), false)
            }
        };
        let ctx = ToolContext {
            principal,
            assurance: Assurance::Account,
            audience: event.audience(),
        };
        let chain = inner.chains.current();
        match inner.agent.run(&chain, &ctx, &mut history, text).await {
            Ok(reply) => {
                // Saving would replace the unread conversation with this turn alone.
                if !loaded {
                    tracing::warn!(%key, "not saving: the stored history could not be read");
                } else if let Err(error) = inner.history.save(key, history).await {
                    tracing::warn!(%key, %error, "cannot save the history");
                }
                Some(reply.reply)
            }
            Err(error) => {
                tracing::warn!(channel = %event.channel, kind = error.kind(), "no provider answered");
                None
            }
        }
    }

    fn show_typing(&self, event: &InboundEvent) -> tokio::task::JoinHandle<()> {
        let channel = self.inner.channels.get(&event.channel);
        let conversation = event.conversation.clone();
        tokio::spawn(async move {
            let Some(channel) = channel else { return };
            loop {
                if let Err(error) = channel.typing(&conversation).await {
                    tracing::debug!(%error, "typing indicator failed");
                    return;
                }
                tokio::time::sleep(TYPING_EVERY).await;
            }
        })
    }

    async fn reply(&self, event: &InboundEvent, text: String) {
        let sent = self
            .inner
            .channels
            .send(&event.channel, event.conversation.clone(), text)
            .await;
        if let Err(error) = sent {
            tracing::warn!(channel = %event.channel, %error, "cannot deliver a reply");
        }
    }
}

#[async_trait]
impl InboundSink for ChannelHost {
    async fn push(&self, event: InboundEvent) {
        let host = self.clone();
        tokio::spawn(async move { host.handle(event).await });
    }

    fn knows(&self, channel: &ChannelId, sender: &str) -> bool {
        // The locale only shapes the principal, not whether there is one.
        self.inner
            .directory
            .resolve(channel, sender, Locale::En)
            .is_some()
    }
}
