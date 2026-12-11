//! Fakes shared by the host and supervisor tests.

mod commands;
mod host;
mod multi_speaker;
mod queue;
mod room;
mod supervisor;
mod timers;
mod voice;
mod watch;

use async_trait::async_trait;
use sintra_channels::{
    Caps, Channel, ChannelFactory, ChannelSettings, ConversationKind, InboundEvent, InboundSink,
    Modality, OutboundMessage,
};
use sintra_shared::{ChannelId, ConversationId, DomainError};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Records what it was asked to send. Sends to a conversation named
/// `hang…` never finish, like a request on a half-open connection.
pub(super) struct FakeChannel {
    id: ChannelId,
    pub(super) sent: Mutex<Vec<OutboundMessage>>,
    pub(super) stopped: AtomicBool,
    /// Set to the token when the platform should reject it.
    refused_token: Option<String>,
    /// Whether `start` never finishes, like a blackholed platform.
    stalls: bool,
    /// Reply streams opened for voice handles (`voice…`).
    pub(super) streams: Mutex<Vec<Arc<voice::FakeStream>>>,
}

impl FakeChannel {
    pub(super) fn new(id: &str) -> Arc<Self> {
        Arc::new(Self {
            id: ChannelId::new(id),
            sent: Mutex::new(Vec::new()),
            stopped: AtomicBool::new(false),
            refused_token: None,
            stalls: false,
            streams: Mutex::default(),
        })
    }

    pub(super) fn texts(&self) -> Vec<String> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .map(|m| m.text.clone())
            .collect()
    }

    /// Waits until `count` messages were sent.
    pub(super) async fn wait_for(&self, count: usize) -> Vec<String> {
        for _ in 0..200 {
            if self.sent.lock().unwrap().len() >= count {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        self.texts()
    }
}

#[async_trait]
impl Channel for FakeChannel {
    fn id(&self) -> &ChannelId {
        &self.id
    }

    fn caps(&self) -> Caps {
        Caps::default()
    }

    async fn start(&self, _sink: Arc<dyn InboundSink>) -> Result<(), DomainError> {
        if self.stalls {
            std::future::pending::<()>().await;
        }
        if let Some(token) = &self.refused_token {
            // A careless adapter that quotes the token; the supervisor must hide it.
            return Err(DomainError::invalid(format!("unauthorized token {token}")));
        }
        Ok(())
    }

    async fn send(&self, message: OutboundMessage) -> Result<(), DomainError> {
        if message.conversation.as_str().starts_with("hang") {
            std::future::pending::<()>().await;
        }
        self.sent.lock().unwrap().push(message);
        Ok(())
    }

    async fn reply_stream(
        &self,
        handle: &str,
        cancel: tokio_util::sync::CancellationToken,
    ) -> Option<Arc<dyn sintra_channels::ReplyStream>> {
        if !handle.starts_with("voice") {
            return None;
        }
        let stream = Arc::new(voice::FakeStream::new(cancel));
        self.streams.lock().unwrap().push(stream.clone());
        Some(stream)
    }

    async fn stop(&self) -> Result<(), DomainError> {
        self.stopped.store(true, Ordering::SeqCst);
        Ok(())
    }
}

/// Builds fake channels and remembers them; a token starting with `bad` fails
/// to start and one starting with `slow` never finishes starting.
pub(super) struct FakeFactory {
    pub(super) built: Mutex<Vec<Arc<FakeChannel>>>,
    pub(super) creates: AtomicUsize,
}

impl ChannelFactory for FakeFactory {
    fn id(&self) -> &'static str {
        "telegram"
    }

    fn create(
        &self,
        token: &str,
        _settings: &ChannelSettings,
    ) -> Result<Arc<dyn Channel>, DomainError> {
        self.creates.fetch_add(1, Ordering::SeqCst);
        let channel = Arc::new(FakeChannel {
            refused_token: token.starts_with("bad").then(|| token.to_owned()),
            stalls: token.starts_with("slow"),
            ..Arc::into_inner(FakeChannel::new("telegram")).unwrap()
        });
        self.built.lock().unwrap().push(channel.clone());
        Ok(channel)
    }
}

/// A text message in a Telegram conversation.
pub(super) fn message(sender: &str, conversation: &str, text: &str) -> InboundEvent {
    InboundEvent {
        channel: ChannelId::new("telegram"),
        conversation: ConversationId::new(conversation),
        kind: ConversationKind::Direct,
        sender: sender.to_owned(),
        sender_name: "Alex".to_owned(),
        text: text.to_owned(),
        modality: Modality::Text,
        voice: None,
        reply_handle: None,
    }
}
