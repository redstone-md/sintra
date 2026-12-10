//! Runs agent turns for messages from chat channels.

use crate::application::lanes::{Admission, ConversationLanes};
use crate::application::rates::TurnRates;
use crate::application::registry::ChannelRegistry;
use crate::domain::chain_source::ChainSource;
use crate::domain::notice::Notice;
use async_trait::async_trait;
use sintra_agent::{Agent, HistoryStore, MAX_MESSAGE_CHARS};
use sintra_channels::{InboundEvent, InboundSink, OutboundMessage};
use sintra_identity::{Assurance, Directory, Principal};
use sintra_shared::{ChannelId, ConversationId, Locale};
use sintra_tools::ToolContext;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

/// How often the typing indicator is renewed; platforms drop it after about five seconds.
const TYPING_EVERY: Duration = Duration::from_secs(4);
/// Channel turns running at once across all conversations; more wait for a slot.
const MAX_TURNS: usize = 4;
/// Longest wait for one reply to be delivered, so a stalled send cannot
/// hold its conversation's lane.
const REPLY_TIMEOUT: Duration = Duration::from_secs(60);

/// A resolved sender's event, waiting for its turn.
type Job = (Principal, InboundEvent);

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
    lanes: ConversationLanes<Job>,
    rates: TurnRates,
    turns: Semaphore,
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
                rates: TurnRates::default(),
                turns: Semaphore::new(MAX_TURNS),
            }),
        }
    }

    /// History key of a channel conversation: `<channel>:<conversation>`.
    pub fn history_key(channel: &ChannelId, conversation: &ConversationId) -> String {
        format!("{channel}:{conversation}")
    }

    /// Handles one event to the end: resolve, run the turn, save, reply.
    /// Unlike [`push`](InboundSink::push) it neither queues nor rate-limits,
    /// so the caller orders the events.
    pub async fn handle(&self, event: InboundEvent) {
        if let Some(principal) = self.resolve(&event) {
            self.turn(principal, event).await;
        }
    }

    /// The sender's principal, or `None` for an account `acl.toml` does not list.
    fn resolve(&self, event: &InboundEvent) -> Option<Principal> {
        let message_locale = Locale::detect(&event.text);
        let principal = self
            .inner
            .directory
            .resolve(&event.channel, &event.sender, message_locale);
        if principal.is_none() {
            // Only the account, so the owner can copy it into acl.toml; never the text.
            tracing::info!(
                account = %format!("{}:{}", event.channel, event.sender),
                "ignoring a message from an account acl.toml does not list"
            );
        }
        principal
    }

    /// Runs the turns of one conversation in order until its queue is empty.
    fn run_lane(&self, key: String, first: Job) {
        let host = self.clone();
        tokio::spawn(async move {
            // Closes the lane if a turn panics, so later messages are not refused
            // forever. Only where panics unwind: release builds abort on panic.
            let abandon = LaneGuard {
                host: &host,
                key: &key,
            };
            let mut next = Some(first);
            while let Some((principal, event)) = next {
                host.turn(principal, event).await;
                next = host.inner.lanes.next(&key);
            }
            std::mem::forget(abandon);
        });
    }

    async fn turn(&self, principal: Principal, event: InboundEvent) {
        let inner = &self.inner;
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
        // Never closed, so acquiring cannot fail.
        let slot = inner.turns.acquire().await;
        let typing = self.show_typing(&event);
        let reply = self.run_turn(&key, principal.clone(), &event, text).await;
        typing.abort();
        // Delivery needs no slot; a slow send must not hold up other conversations.
        drop(slot);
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
        let send = self
            .inner
            .channels
            .send(&event.channel, OutboundMessage::reply(event, text));
        match tokio::time::timeout(REPLY_TIMEOUT, send).await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => {
                tracing::warn!(channel = %event.channel, %error, "cannot deliver a reply");
            }
            Err(_) => tracing::warn!(channel = %event.channel, "delivering a reply timed out"),
        }
    }
}

#[async_trait]
impl InboundSink for ChannelHost {
    async fn push(&self, event: InboundEvent) {
        let Some(principal) = self.resolve(&event) else {
            return;
        };
        if !self.inner.rates.allow(&principal) {
            tracing::info!(principal = %principal.id, "dropping a message over the rate limit");
            return;
        }
        let key = Self::history_key(&event.channel, &event.conversation);
        // Admitted here, in the order the adapter pushes, so turns keep that order.
        match self.inner.lanes.admit(&key, (principal, event)) {
            Admission::Run(job) => self.run_lane(key, job),
            Admission::Queued => {}
            Admission::Full { job, first } => {
                let (principal, event) = job;
                tracing::info!(principal = %principal.id, "dropping a message: the conversation is busy");
                if first {
                    let host = self.clone();
                    let notice = Notice::Busy.text(principal.locale);
                    tokio::spawn(async move { host.reply(&event, notice).await });
                }
            }
        }
    }

    fn knows(&self, channel: &ChannelId, sender: &str) -> bool {
        // The locale only shapes the principal, not whether there is one.
        self.inner
            .directory
            .resolve(channel, sender, Locale::En)
            .is_some()
    }
}

/// Drops a lane whose runner is unwinding; forgotten when the runner ends normally.
/// Release builds set `panic = "abort"`, so there a panic ends the process
/// and this guard never runs.
struct LaneGuard<'a> {
    host: &'a ChannelHost,
    key: &'a str,
}

impl Drop for LaneGuard<'_> {
    fn drop(&mut self) {
        self.host.inner.lanes.abandon(self.key);
    }
}
