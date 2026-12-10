//! The Telegram channel: long polling in, `sendMessage` out.

use super::error::domain_error;
use super::mapping::{BotIdentity, target};
use super::menu;
use super::poller::Poller;
use crate::domain::addressing::GroupAddressing;
use crate::domain::caps::Caps;
use crate::domain::channel::{Channel, InboundSink};
use crate::domain::event::OutboundMessage;
use crate::domain::split::{Measure, TELEGRAM_MAX_CHARS, split_message_by};
use async_trait::async_trait;
use sintra_shared::{ChannelId, ConversationId, DomainError};
use std::sync::atomic::AtomicI32;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use teloxide::payloads::{SendChatActionSetters, SendMessageSetters};
use teloxide::prelude::Requester;
use teloxide::types::{ChatAction, ChatId, ThreadId};
use teloxide::{Bot, RequestError};
use tokio::sync::watch;
use tokio::task::JoinHandle;

/// How long `stop` waits for the loop to confirm handled updates.
const STOP_GRACE: Duration = Duration::from_secs(5);
/// Longest flood-control pause `send` waits out; a longer one fails the send.
const MAX_RETRY_WAIT: Duration = Duration::from_secs(30);

struct Receiver {
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

/// Telegram bot adapter. Private chats are always answered; groups only when
/// the bot is mentioned, replied to or called by name.
pub struct TelegramChannel {
    id: ChannelId,
    bot: Bot,
    addressing: GroupAddressing,
    receiver: Mutex<Option<Receiver>>,
    failure: Arc<Mutex<Option<String>>>,
    offset: Arc<AtomicI32>,
}

impl TelegramChannel {
    /// Creates a stopped adapter for `bot`, answering in groups to `addressing`.
    /// Polling starts at `offset` and keeps it current, so an adapter built
    /// later with the same `offset` does not see handled updates again.
    pub fn new(
        id: ChannelId,
        bot: Bot,
        addressing: GroupAddressing,
        offset: Arc<AtomicI32>,
    ) -> Self {
        Self {
            id,
            bot,
            addressing,
            receiver: Mutex::new(None),
            failure: Arc::new(Mutex::new(None)),
            offset,
        }
    }

    async fn send_part(
        &self,
        chat: ChatId,
        topic: Option<ThreadId>,
        text: String,
    ) -> Result<(), RequestError> {
        let mut request = self.bot.send_message(chat, text);
        if let Some(topic) = topic {
            request = request.message_thread_id(topic);
        }
        request.await.map(|_| ())
    }

    fn take_receiver(&self) -> Option<Receiver> {
        self.receiver
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .take()
    }
}

#[async_trait]
impl Channel for TelegramChannel {
    fn id(&self) -> &ChannelId {
        &self.id
    }

    fn caps(&self) -> Caps {
        // Only what this adapter does: plain text messages, no edits or buttons yet.
        Caps::default()
    }

    async fn start(&self, sink: Arc<dyn InboundSink>) -> Result<(), DomainError> {
        let me = self.bot.get_me().await.map_err(|e| domain_error(&e))?;
        tracing::info!(channel = %self.id, bot = %me.username(), "telegram bot authorized");
        menu::register(&self.bot, &self.id).await;
        *self.failure.lock().unwrap_or_else(|p| p.into_inner()) = None;
        let poller = Poller {
            channel: self.id.clone(),
            bot: self.bot.clone(),
            me: BotIdentity {
                id: me.user.id,
                mention: format!("@{}", me.username()),
            },
            addressing: self.addressing.clone(),
            sink,
            failure: self.failure.clone(),
            offset: self.offset.clone(),
        };
        let (stop, stopped) = watch::channel(false);
        let task = tokio::spawn(poller.run(stopped));
        if let Some(old) = self
            .receiver
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .replace(Receiver { stop, task })
        {
            old.task.abort();
        }
        Ok(())
    }

    async fn send(&self, message: OutboundMessage) -> Result<(), DomainError> {
        let (chat, topic) = target(&message.conversation)?;
        for part in split_message_by(&message.text, TELEGRAM_MAX_CHARS, Measure::Utf16) {
            let sent = match self.send_part(chat, topic, part.clone()).await {
                Err(RequestError::RetryAfter(wait)) if wait.duration() <= MAX_RETRY_WAIT => {
                    tokio::time::sleep(wait.duration()).await;
                    self.send_part(chat, topic, part).await
                }
                other => other,
            };
            sent.map_err(|e| domain_error(&e))?;
        }
        Ok(())
    }

    async fn typing(&self, conversation: &ConversationId) -> Result<(), DomainError> {
        let (chat, topic) = target(conversation)?;
        let mut request = self.bot.send_chat_action(chat, ChatAction::Typing);
        if let Some(topic) = topic {
            request = request.message_thread_id(topic);
        }
        request.await.map(|_| ()).map_err(|e| domain_error(&e))
    }

    fn failure(&self) -> Option<String> {
        self.failure
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    async fn stop(&self) -> Result<(), DomainError> {
        let Some(Receiver { stop, mut task }) = self.take_receiver() else {
            return Ok(());
        };
        // The loop is gone already when polling failed; then there is no one to tell.
        let _ = stop.send(true);
        if tokio::time::timeout(STOP_GRACE, &mut task).await.is_err() {
            task.abort();
        }
        Ok(())
    }
}
