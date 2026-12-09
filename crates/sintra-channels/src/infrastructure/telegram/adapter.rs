//! The Telegram channel: long polling in, `sendMessage` out.

use super::error::domain_error;
use super::mapping::BotIdentity;
use super::poller::Poller;
use crate::domain::addressing::GroupAddressing;
use crate::domain::caps::Caps;
use crate::domain::channel::{Channel, InboundSink};
use crate::domain::event::OutboundMessage;
use crate::domain::split::{Measure, TELEGRAM_MAX_CHARS, split_message_by};
use async_trait::async_trait;
use sintra_shared::{ChannelId, ConversationId, DomainError};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use teloxide::prelude::Requester;
use teloxide::types::{ChatAction, ChatId};
use teloxide::{Bot, RequestError};
use tokio::sync::watch;
use tokio::task::JoinHandle;

/// How long `stop` waits for the loop to confirm handled updates.
const STOP_GRACE: Duration = Duration::from_secs(5);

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
}

impl TelegramChannel {
    /// Creates a stopped adapter for `bot`, answering in groups to `addressing`.
    pub fn new(id: ChannelId, bot: Bot, addressing: GroupAddressing) -> Self {
        Self {
            id,
            bot,
            addressing,
            receiver: Mutex::new(None),
            failure: Arc::new(Mutex::new(None)),
        }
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
        let chat = chat_id(&message.conversation)?;
        for part in split_message_by(&message.text, TELEGRAM_MAX_CHARS, Measure::Utf16) {
            let sent = match self.bot.send_message(chat, part.clone()).await {
                Err(RequestError::RetryAfter(wait)) => {
                    tokio::time::sleep(wait.duration()).await;
                    self.bot.send_message(chat, part).await
                }
                other => other,
            };
            sent.map_err(|e| domain_error(&e))?;
        }
        Ok(())
    }

    async fn typing(&self, conversation: &ConversationId) -> Result<(), DomainError> {
        self.bot
            .send_chat_action(chat_id(conversation)?, ChatAction::Typing)
            .await
            .map(|_| ())
            .map_err(|e| domain_error(&e))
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

/// Telegram chat id of a conversation; ids are signed 64-bit numbers.
fn chat_id(conversation: &ConversationId) -> Result<ChatId, DomainError> {
    conversation
        .as_str()
        .parse()
        .map(ChatId)
        .map_err(|_| DomainError::invalid("a Telegram conversation id must be a number"))
}
