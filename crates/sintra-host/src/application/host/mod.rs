//! Runs agent turns and commands for messages from chat channels.

mod quick;
mod spoken;
mod turn;
mod watch;

pub use watch::ProactiveTurn;

use crate::application::commands::CommandService;
use crate::application::lanes::{Admission, ConversationLanes};
use crate::application::rates::TurnRates;
use crate::application::registry::ChannelRegistry;
use crate::domain::command::Command;
use crate::domain::notice::Notice;
use async_trait::async_trait;
use sintra_channels::{InboundEvent, InboundSink};
use sintra_identity::{
    AccessRequest, Account, Assurance, Decision, Directory, Principal, UnknownAccounts,
};
use sintra_shared::{ChannelId, ConversationId, Locale};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Semaphore;

/// Channel turns running at once across all conversations; more wait for a slot.
const MAX_TURNS: usize = 4;

/// A resolved sender's event, waiting for its turn.
struct Job {
    principal: Principal,
    event: InboundEvent,
    /// Nobody asked just now: a watch noticed a change. Such a turn skips
    /// commands and the timer phrases, and its note may be long.
    proactive: bool,
    /// When the host got it, for the turn's queue stage.
    arrived: Instant,
}

impl Job {
    fn asked(principal: Principal, event: InboundEvent) -> Self {
        Self {
            principal,
            event,
            proactive: false,
            arrived: Instant::now(),
        }
    }

    /// Folds `later`, a phrase said in the same voice room, into this
    /// waiting job: one turn then answers both, as the later speaker, whose
    /// principal the tools run as. Hands `later` back for anything else.
    fn fold(&mut self, later: Job) -> Option<Job> {
        if self.proactive || later.proactive || !self.event.batches_with(&later.event) {
            return Some(later);
        }
        self.event = later.event.after(self.event.clone());
        self.principal = later.principal;
        None
    }
}

/// The [`InboundSink`] adapters push to. Cheap to clone.
#[derive(Clone)]
pub struct ChannelHost {
    inner: Arc<Inner>,
}

struct Inner {
    commands: Arc<CommandService>,
    directory: Directory,
    unknown: Arc<UnknownAccounts>,
    channels: Arc<ChannelRegistry>,
    lanes: ConversationLanes<Job>,
    rates: TurnRates,
    turns: Semaphore,
}

impl ChannelHost {
    /// Creates the host. Senders the `directory` does not resolve are ignored.
    /// Turns take their agent, chain, history and cancellation from `commands`,
    /// which the dashboard shares.
    pub fn new(
        commands: Arc<CommandService>,
        directory: Directory,
        channels: Arc<ChannelRegistry>,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                commands,
                directory,
                unknown: Arc::new(UnknownAccounts::new()),
                channels,
                lanes: ConversationLanes::default(),
                rates: TurnRates::default(),
                turns: Semaphore::new(MAX_TURNS),
            }),
        }
    }

    /// Senders ignored because `acl.toml` does not list them, for the
    /// dashboard's Users page.
    pub fn unknown_accounts(&self) -> Arc<UnknownAccounts> {
        self.inner.unknown.clone()
    }

    /// History key of a channel conversation: `<channel>:<conversation>`.
    pub fn history_key(channel: &ChannelId, conversation: &ConversationId) -> String {
        format!("{channel}:{conversation}")
    }

    /// Handles one event to the end: resolve, then run the command or the
    /// turn, save, reply. Unlike [`push`](InboundSink::push) it neither queues
    /// nor rate-limits, so the caller orders the events.
    pub async fn handle(&self, event: InboundEvent) {
        if let Some(principal) = self.resolve(&event) {
            self.turn(Job::asked(principal, event)).await;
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
            let account = Account::new(event.channel.clone(), &event.sender);
            self.inner.unknown.record(&account, &event.sender_name);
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
            while let Some(job) = next {
                host.turn(job).await;
                next = host.inner.lanes.next(&key);
            }
            std::mem::forget(abandon);
        });
    }
}

#[async_trait]
impl InboundSink for ChannelHost {
    async fn push(&self, event: InboundEvent) {
        let Some(principal) = self.resolve(&event) else {
            return;
        };
        let key = Self::history_key(&event.channel, &event.conversation);
        // A phrase said while the room's turn runs joins the one waiting
        // for the next turn, so it is neither dropped as busy nor charged
        // as a turn of its own.
        let Some(Job {
            principal, event, ..
        }) = self
            .inner
            .lanes
            .fold(&key, Job::asked(principal, event), Job::fold)
        else {
            tracing::debug!(%key, "a voice phrase joined the waiting turn");
            return;
        };
        if !self.inner.rates.allow(&principal) {
            tracing::info!(principal = %principal.id, "dropping a message over the rate limit");
            return;
        }
        // `/stop`, `/status` and the like must not wait behind the turn they are about.
        if Command::parse(&event.text).is_some_and(|c| c.is_immediate()) {
            let host = self.clone();
            tokio::spawn(async move { host.turn(Job::asked(principal, event)).await });
            return;
        }
        // Admitted here, in the order the adapter pushes, so turns keep that order.
        match self.inner.lanes.admit(&key, Job::asked(principal, event)) {
            Admission::Run(job) => self.run_lane(key, job),
            Admission::Queued => {}
            Admission::Full { job, first } => {
                let Job {
                    principal, event, ..
                } = job;
                tracing::info!(principal = %principal.id, "dropping a message: the conversation is busy");
                if first {
                    let host = self.clone();
                    let notice = Notice::Busy.text(principal.locale);
                    tokio::spawn(async move { host.reply(&event, notice).await });
                }
            }
        }
    }

    async fn answered(&self, event: InboundEvent, reply: &str) {
        if self.resolve(&event).is_some() {
            self.note_quick(&event, reply);
        }
    }

    fn knows(&self, channel: &ChannelId, sender: &str) -> bool {
        // The locale only shapes the principal, not whether there is one.
        self.inner
            .directory
            .resolve(channel, sender, Locale::En)
            .is_some()
    }

    fn permits(
        &self,
        channel: &ChannelId,
        sender: &str,
        capability: &str,
        audience: usize,
    ) -> bool {
        let Some(principal) = self.inner.directory.resolve(channel, sender, Locale::En) else {
            return false;
        };
        let decision = self.inner.commands.gate().check(&AccessRequest {
            principal: &principal,
            assurance: Assurance::Account,
            capability,
            audience,
        });
        decision == Decision::Allow
    }

    fn locale(&self, channel: &ChannelId, sender: &str) -> Option<Locale> {
        self.inner.directory.locale(channel, sender)
    }

    fn person(&self, channel: &ChannelId, sender: &str) -> Option<String> {
        let principal = self.inner.directory.resolve(channel, sender, Locale::En)?;
        let id = principal.id.as_str();
        (!id.starts_with(sintra_identity::GUEST_PREFIX)).then(|| id.to_owned())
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
