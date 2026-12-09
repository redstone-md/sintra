//! Long polling loop: receives updates and pushes events to the sink.

use super::error::{domain_error, is_fatal};
use super::mapping::{BotIdentity, to_event};
use super::members;
use crate::domain::addressing::GroupAddressing;
use crate::domain::channel::InboundSink;
use crate::domain::event::ConversationKind;
use crate::infrastructure::members::MemberCounts;
use sintra_shared::ChannelId;
use std::future::IntoFuture;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use teloxide::Bot;
use teloxide::payloads::GetUpdatesSetters;
use teloxide::prelude::Requester;
use teloxide::types::{AllowedUpdate, ChatId, Message, UpdateKind};
use tokio::sync::watch;

/// Seconds Telegram holds a `getUpdates` request open when there is nothing new.
/// Must stay below the 17 s request timeout of the client `Bot::new` builds,
/// or every quiet poll fails as a network error.
const POLL_SECONDS: u32 = 10;
/// Network failures in a row after which the channel reports an error, so
/// the status shows the outage and the supervisor reconnects.
const MAX_FAILURES: u32 = 6;
/// Longest pause between attempts after a network failure.
const MAX_BACKOFF: Duration = Duration::from_secs(30);

/// Everything the receive loop needs; moved into its task.
pub(crate) struct Poller {
    pub channel: ChannelId,
    pub bot: Bot,
    pub me: BotIdentity,
    pub addressing: GroupAddressing,
    pub sink: Arc<dyn InboundSink>,
    pub failure: Arc<Mutex<Option<String>>>,
    /// Next update id to ask for; outlives the poller so a restart resumes.
    pub offset: Arc<AtomicI32>,
}

impl Poller {
    /// Receives until `stop` flips or polling fails for good.
    pub(crate) async fn run(self, mut stop: watch::Receiver<bool>) {
        let counts = MemberCounts::default();
        let mut offset = self.offset.load(Ordering::SeqCst);
        let mut failures = 0;
        loop {
            let request = self
                .bot
                .get_updates()
                .offset(offset)
                .timeout(POLL_SECONDS)
                .allowed_updates([AllowedUpdate::Message]);
            let result = tokio::select! {
                _ = stop.changed() => break,
                result = request.into_future() => result,
            };
            match result {
                Ok(updates) => {
                    failures = 0;
                    for update in updates {
                        offset = update.id.as_offset();
                        self.offset.store(offset, Ordering::SeqCst);
                        if let UpdateKind::Message(message) = update.kind {
                            self.forward(&message, &counts).await;
                        }
                    }
                }
                Err(error) => {
                    let reason = domain_error(&error).message().to_owned();
                    failures += 1;
                    if is_fatal(&error) || failures >= MAX_FAILURES {
                        self.fail(reason);
                        // Usually still reachable after a fatal error; the stored
                        // offset covers the case where it is not.
                        self.acknowledge(offset).await;
                        return;
                    }
                    tracing::warn!(channel = %self.channel, %reason, "telegram polling failed, retrying");
                    let pause = Duration::from_secs(1 << failures.min(5)).min(MAX_BACKOFF);
                    tokio::select! {
                        _ = stop.changed() => break,
                        () = tokio::time::sleep(pause) => {}
                    }
                }
            }
        }
        self.acknowledge(offset).await;
    }

    async fn forward(&self, message: &Message, counts: &MemberCounts<ChatId>) {
        let Some(mut event) = to_event(&self.channel, message, &self.me, &self.addressing) else {
            return;
        };
        if let ConversationKind::Group { .. } = event.kind
            && self.sink.knows(&event.channel, &event.sender)
        {
            event.kind = ConversationKind::Group {
                members: counts
                    .people(message.chat.id, || {
                        members::people(&self.bot, message.chat.id)
                    })
                    .await,
            };
        }
        self.sink.push(event).await;
    }

    /// Confirms the updates already handled, so a restart does not answer them twice.
    async fn acknowledge(&self, offset: i32) {
        if offset == 0 {
            return;
        }
        let confirm = self.bot.get_updates().offset(offset).limit(1).timeout(0);
        if let Err(error) = confirm.await {
            tracing::debug!(channel = %self.channel, error = %domain_error(&error), "could not confirm updates");
        }
    }

    fn fail(&self, reason: String) {
        tracing::warn!(channel = %self.channel, %reason, "telegram polling stopped");
        *self.failure.lock().unwrap_or_else(|p| p.into_inner()) = Some(reason);
    }
}
