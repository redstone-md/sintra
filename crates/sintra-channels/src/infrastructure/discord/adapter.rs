//! The Discord channel: gateway events in, REST messages out.

use super::connection::Connection;
use super::error::domain_error;
use super::handler::Handler;
use super::mapping::BotIdentity;
use super::pending::PendingInteractions;
use super::voice::{self, Live, VoiceHub, parse_voice_handle};
use crate::domain::addressing::GroupAddressing;
use crate::domain::caps::Caps;
use crate::domain::channel::{Channel, InboundSink};
use crate::domain::delivery::{direct_user, parse_announce};
use crate::domain::event::OutboundMessage;
use crate::domain::split::{DISCORD_MAX_CHARS, split_message};
use async_trait::async_trait;
use serenity::all::{
    ClientBuilder, CreateAllowedMentions, CreateInteractionResponseFollowup, CreateMessage,
    EditInteractionResponse, GatewayIntents, Http, HttpBuilder,
};
use serenity::builder::Builder;
use sintra_shared::{ChannelId, ConversationId, DomainError};
use songbird::SerenityInit;
use std::num::NonZeroU64;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::oneshot;

/// How long `start` waits for Discord to accept the token and name the gateway.
const AUTHORIZE_WAIT: Duration = Duration::from_secs(5);
/// How long `start` waits for the gateway's `READY`. With `AUTHORIZE_WAIT`
/// and a failed start's close this stays within the supervisor's 30 s.
const READY_WAIT: Duration = Duration::from_secs(15);
/// Longest REST request, so a send on a half-open connection fails instead of hanging.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
/// Longest wait for a REST connection to open.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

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
    pending: Arc<PendingInteractions>,
    voice: Option<VoiceHub>,
}

impl DiscordChannel {
    /// Creates a stopped adapter for the bot `token`, answering in guilds to
    /// `addressing`, with voice rooms and music when `voice` is set. Fails
    /// only when the HTTP client cannot be built.
    pub fn new(
        id: ChannelId,
        token: String,
        addressing: GroupAddressing,
        voice: Option<VoiceHub>,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            id,
            http: Arc::new(http(&token)?),
            token,
            addressing,
            connection: Mutex::new(None),
            failure: Arc::new(Mutex::new(None)),
            pending: Arc::default(),
            voice,
        })
    }

    /// Completes a deferred command: the first part replaces Discord's
    /// "thinking" note, the rest follow as follow-up messages.
    async fn answer_interaction(&self, token: &str, text: &str) -> Result<(), DomainError> {
        for (index, part) in split_message(text, DISCORD_MAX_CHARS)
            .into_iter()
            .enumerate()
        {
            let sent = if index == 0 {
                EditInteractionResponse::new()
                    .content(part)
                    .allowed_mentions(CreateAllowedMentions::new())
                    .execute(&self.http, token)
                    .await
            } else {
                CreateInteractionResponseFollowup::new()
                    .content(part)
                    .allowed_mentions(CreateAllowedMentions::new())
                    .execute(&self.http, (None, token))
                    .await
            };
            sent.map_err(|e| domain_error(&e))?;
        }
        Ok(())
    }

    fn replace_connection(&self, next: Option<Connection>) -> Option<Connection> {
        let mut slot = self.connection.lock().unwrap_or_else(|p| p.into_inner());
        std::mem::replace(&mut *slot, next)
    }
}

/// A REST client with timeouts; serenity's default client has none.
fn http(token: &str) -> Result<Http, DomainError> {
    let client = reqwest_serenity::Client::builder()
        .use_rustls_tls()
        .timeout(REQUEST_TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        .map_err(|_| DomainError::unavailable("cannot build the Discord HTTP client"))?;
    Ok(HttpBuilder::new(token).client(client).build())
}

/// Guild and direct messages with their text, and for voice the guilds and
/// voice states (who sits in which channel). Message Content is privileged:
/// the bot owner switches it on in the developer portal.
fn intents(voice: bool) -> GatewayIntents {
    let text = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;
    if voice {
        text | GatewayIntents::GUILDS | GatewayIntents::GUILD_VOICE_STATES
    } else {
        text
    }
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
        let (ready, is_ready) = oneshot::channel();
        let stopping = Arc::new(AtomicBool::new(false));
        let gateway_http = http(&self.token)?;
        let songbird = self.voice.as_ref().map(|_| voice::songbird());
        let host = sink.clone();
        let authorized = tokio::time::timeout(AUTHORIZE_WAIT, async {
            let me = self.http.get_current_user().await?;
            tracing::info!(channel = %self.id, bot = %me.name, "discord bot authorized");
            let handler = Handler {
                channel: self.id.clone(),
                http: self.http.clone(),
                me: BotIdentity::new(me.id),
                addressing: self.addressing.clone(),
                sink,
                counts: Default::default(),
                ready: Mutex::new(Some(ready)),
                stopping: stopping.clone(),
                pending: self.pending.clone(),
                registered: AtomicBool::new(false),
                voice: self.voice.clone(),
            };
            let builder = ClientBuilder::new_with_http(gateway_http, intents(songbird.is_some()))
                .event_handler(handler);
            match &songbird {
                Some(songbird) => builder.register_songbird_with(songbird.clone()).await,
                None => builder.await,
            }
        })
        .await
        .map_err(|_| DomainError::unavailable("Discord did not answer in time"))?;
        let client = authorized.map_err(|e| domain_error(&e))?;
        if let (Some(hub), Some(songbird)) = (&self.voice, songbird) {
            hub.attach(Live {
                songbird,
                http: self.http.clone(),
                cache: client.cache.clone(),
                sink: host,
                channel: self.id.clone(),
                client: voice::stream_client()?,
            });
        }
        *self.failure.lock().unwrap_or_else(|p| p.into_inner()) = None;
        let (connection, ended) =
            Connection::spawn(self.id.clone(), client, self.failure.clone(), stopping);
        // Stored before waiting, so `stop` still finds it when `start` is cancelled.
        if let Some(old) = self.replace_connection(Some(connection)) {
            old.close().await;
        }
        let outcome = tokio::select! {
            ready = is_ready => ready.map_err(|_| not_ready()),
            ended = ended => Err(ended.unwrap_or_else(|_| not_ready())),
            () = tokio::time::sleep(READY_WAIT) => Err(not_ready()),
        };
        if outcome.is_err()
            && let Some(connection) = self.replace_connection(None)
        {
            connection.close().await;
        }
        outcome
    }

    async fn send(&self, message: OutboundMessage) -> Result<(), DomainError> {
        if let Some(target) = message.reply_handle.as_deref().and_then(parse_announce) {
            let hub = self
                .voice
                .as_ref()
                .ok_or_else(|| DomainError::unavailable("Discord voice is off"))?;
            return hub.announce(target, &message.text).await;
        }
        // A reply to a spoken turn is spoken back in its voice channel.
        if let (Some(hub), Some(target)) = (
            &self.voice,
            message.reply_handle.as_deref().and_then(parse_voice_handle),
        ) {
            return hub.speak(target, &message.text).await;
        }
        let deferred = message
            .reply_handle
            .as_deref()
            .and_then(|id| self.pending.take(id));
        if let Some(token) = deferred {
            return self.answer_interaction(&token, &message.text).await;
        }
        let channel = match direct_user(&message.conversation) {
            Some(user) => super::direct::open(&self.http, user).await?,
            None => channel_id(&message.conversation)?,
        };
        for part in split_message(&message.text, DISCORD_MAX_CHARS) {
            channel
                .send_message(&self.http, reply(part))
                .await
                .map_err(|e| domain_error(&e))?;
        }
        Ok(())
    }

    async fn reply_stream(
        &self,
        handle: &str,
        cancel: tokio_util::sync::CancellationToken,
    ) -> Option<Arc<dyn crate::ReplyStream>> {
        let target = parse_voice_handle(handle)?;
        self.voice.as_ref()?.reply_stream(target, cancel).await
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
        if let Some(hub) = &self.voice {
            hub.detach().await;
        }
        if let Some(connection) = self.replace_connection(None) {
            connection.close().await;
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
