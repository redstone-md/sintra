//! The Discord channel: gateway events in, REST messages out.

use super::error::domain_error;
use super::handler::Handler;
use super::mapping::BotIdentity;
use crate::domain::addressing::GroupAddressing;
use crate::domain::caps::Caps;
use crate::domain::channel::{Channel, InboundSink};
use crate::domain::event::OutboundMessage;
use crate::domain::split::{DISCORD_MAX_CHARS, split_message};
use async_trait::async_trait;
use serenity::all::{
    ClientBuilder, CreateAllowedMentions, CreateMessage, GatewayIntents, Http, ShardManager,
};
use sintra_shared::{ChannelId, ConversationId, DomainError};
use std::num::NonZeroU64;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// How long `start` waits for the gateway's `READY`; the supervisor allows 30 s.
const READY_WAIT: Duration = Duration::from_secs(20);
/// How long `stop` waits for the shards to close.
const STOP_GRACE: Duration = Duration::from_secs(5);

struct Connection {
    shards: Arc<ShardManager>,
    stopping: Arc<AtomicBool>,
    task: JoinHandle<Option<DomainError>>,
}

/// Discord bot adapter. Direct messages are always answered; guild channels
/// only when the bot is mentioned, replied to or called by name.
pub struct DiscordChannel {
    id: ChannelId,
    // Not `Debug`, and only handed to serenity, so the token cannot reach a log.
    token: String,
    http: Arc<Http>,
    addressing: GroupAddressing,
    connection: Mutex<Option<Connection>>,
    failure: Arc<Mutex<Option<String>>>,
}

impl DiscordChannel {
    /// Creates a stopped adapter for the bot `token`, answering in guilds to `addressing`.
    pub fn new(id: ChannelId, token: String, addressing: GroupAddressing) -> Self {
        Self {
            id,
            http: Arc::new(Http::new(&token)),
            token,
            addressing,
            connection: Mutex::new(None),
            failure: Arc::new(Mutex::new(None)),
        }
    }

    fn replace_connection(&self, next: Option<Connection>) -> Option<Connection> {
        let mut slot = self.connection.lock().unwrap_or_else(|p| p.into_inner());
        std::mem::replace(&mut *slot, next)
    }

    /// Runs the gateway until it fails for good or `stop` is called; a
    /// failure is recorded for the supervisor and returned for `start`.
    fn spawn_gateway(
        &self,
        mut client: serenity::Client,
        stopping: Arc<AtomicBool>,
    ) -> JoinHandle<Option<DomainError>> {
        let channel = self.id.clone();
        let failure = self.failure.clone();
        tokio::spawn(async move {
            let result = client.start().await;
            if stopping.load(Ordering::SeqCst) {
                return None;
            }
            let error = match result {
                Err(error) => domain_error(&error),
                Ok(()) => DomainError::unavailable("the Discord connection closed"),
            };
            tracing::warn!(channel = %channel, reason = %error.message(), "discord gateway stopped");
            *failure.lock().unwrap_or_else(|p| p.into_inner()) = Some(error.message().to_owned());
            Some(error)
        })
    }
}

/// Guild and direct messages with their text. Message Content is privileged:
/// the bot owner switches it on in the developer portal.
fn intents() -> GatewayIntents {
    GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
}

#[async_trait]
impl Channel for DiscordChannel {
    fn id(&self) -> &ChannelId {
        &self.id
    }

    fn caps(&self) -> Caps {
        // Only what this adapter does: plain text messages, no edits or buttons yet.
        Caps::default()
    }

    async fn start(&self, sink: Arc<dyn InboundSink>) -> Result<(), DomainError> {
        let me = self
            .http
            .get_current_user()
            .await
            .map_err(|e| domain_error(&e))?;
        tracing::info!(channel = %self.id, bot = %me.name, "discord bot authorized");
        *self.failure.lock().unwrap_or_else(|p| p.into_inner()) = None;
        let (ready, is_ready) = oneshot::channel();
        let handler = Handler {
            channel: self.id.clone(),
            http: self.http.clone(),
            me: BotIdentity::new(me.id),
            addressing: self.addressing.clone(),
            sink,
            counts: Default::default(),
            ready: Mutex::new(Some(ready)),
        };
        let client = ClientBuilder::new_with_http(Http::new(&self.token), intents())
            .event_handler(handler)
            .await
            .map_err(|e| domain_error(&e))?;
        let shards = client.shard_manager.clone();
        let stopping = Arc::new(AtomicBool::new(false));
        let mut task = self.spawn_gateway(client, stopping.clone());
        let outcome = tokio::select! {
            ready = is_ready => ready.map_err(|_| None),
            // The task is finished here and must not be awaited again by `close`.
            ended = &mut task => return Err(ended.ok().flatten().unwrap_or_else(not_ready)),
            () = tokio::time::sleep(READY_WAIT) => Err(None),
        };
        let connection = Connection {
            shards,
            stopping,
            task,
        };
        match outcome {
            Ok(()) => {
                if let Some(old) = self.replace_connection(Some(connection)) {
                    close(old).await;
                }
                Ok(())
            }
            Err(error) => {
                close(connection).await;
                Err(error.unwrap_or_else(not_ready))
            }
        }
    }

    async fn send(&self, message: OutboundMessage) -> Result<(), DomainError> {
        let channel = channel_id(&message.conversation)?;
        for part in split_message(&message.text, DISCORD_MAX_CHARS) {
            channel
                .send_message(&self.http, reply(part))
                .await
                .map_err(|e| domain_error(&e))?;
        }
        Ok(())
    }

    async fn typing(&self, conversation: &ConversationId) -> Result<(), DomainError> {
        channel_id(conversation)?
            .broadcast_typing(&self.http)
            .await
            .map_err(|e| domain_error(&e))
    }

    fn failure(&self) -> Option<String> {
        self.failure
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    async fn stop(&self) -> Result<(), DomainError> {
        if let Some(connection) = self.replace_connection(None) {
            close(connection).await;
        }
        Ok(())
    }
}

/// A reply that pings nobody: the text comes from the model, which a guest or
/// injected content can steer into `@everyone` or role mentions.
fn reply(text: String) -> CreateMessage {
    CreateMessage::new()
        .content(text)
        .allowed_mentions(CreateAllowedMentions::new())
}

fn not_ready() -> DomainError {
    DomainError::unavailable("the Discord gateway did not get ready in time")
}

/// Closes the shards, waiting a little for a clean close before aborting.
async fn close(connection: Connection) {
    let Connection {
        shards,
        stopping,
        mut task,
    } = connection;
    stopping.store(true, Ordering::SeqCst);
    let closed = async {
        shards.shutdown_all().await;
        let _ = (&mut task).await;
    };
    if tokio::time::timeout(STOP_GRACE, closed).await.is_err() {
        task.abort();
    }
}

/// Discord channel id of a conversation; ids are non-zero 64-bit snowflakes.
fn channel_id(conversation: &ConversationId) -> Result<serenity::all::ChannelId, DomainError> {
    conversation
        .as_str()
        .parse::<NonZeroU64>()
        .map(serenity::all::ChannelId::from)
        .map_err(|_| DomainError::invalid("a Discord conversation id must be a snowflake"))
}

#[cfg(test)]
mod tests {
    use super::reply;

    #[test]
    fn a_reply_parses_no_mentions() {
        let message = serde_json::to_value(reply("@everyone <@&1> <@2>".to_owned())).unwrap();
        assert_eq!(message["allowed_mentions"]["parse"], serde_json::json!([]));
    }
}
