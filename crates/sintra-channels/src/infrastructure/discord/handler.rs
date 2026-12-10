//! Gateway event handler: forwards messages meant for the assistant to the sink.

use super::commands;
use super::error::domain_error;
use super::mapping::{BotIdentity, to_event};
use super::pending::PendingInteractions;
use super::voice::VoiceHub;
use crate::domain::addressing::GroupAddressing;
use crate::domain::channel::InboundSink;
use crate::domain::event::{ConversationKind, InboundEvent, Modality};
use crate::infrastructure::members::MemberCounts;
use serenity::all::{
    Command, CommandInteraction, Context, EventHandler, GuildId, Http, Interaction, Message, Ready,
    VoiceState,
};
use sintra_shared::{ChannelId, ConversationId};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;

/// Everything the gateway callbacks need; owned by the serenity client.
pub(crate) struct Handler {
    pub channel: ChannelId,
    pub http: Arc<Http>,
    pub me: BotIdentity,
    pub addressing: GroupAddressing,
    pub sink: Arc<dyn InboundSink>,
    pub counts: MemberCounts<GuildId>,
    /// Fired by the first `READY`, which tells `start` the gateway accepted the bot.
    pub ready: Mutex<Option<oneshot::Sender<()>>>,
    /// Set when the connection is closed. serenity can still start a shard
    /// after that, so the handler closes it and forwards nothing.
    pub stopping: Arc<AtomicBool>,
    /// Tokens of deferred command interactions, shared with the adapter's `send`.
    pub pending: Arc<PendingInteractions>,
    /// Set once the application commands are registered; `READY` repeats on reconnects.
    pub registered: AtomicBool,
    /// Voice rooms and music, when voice is on.
    pub voice: Option<VoiceHub>,
}

impl Handler {
    fn stopped(&self, ctx: &Context) -> bool {
        let stopped = self.stopping.load(Ordering::SeqCst);
        if stopped {
            ctx.shard.shutdown_clean();
        }
        stopped
    }

    /// Pushes `message` to the sink if it is meant for the assistant and the
    /// connection is still open.
    async fn forward(&self, message: &Message) {
        if self.voice_text(message).await {
            return;
        }
        let Some(mut event) = to_event(&self.channel, message, &self.me, &self.addressing) else {
            return;
        };
        if self.voice_phrase(message, &event.text).await {
            return;
        }
        if let (ConversationKind::Group { .. }, Some(guild)) = (event.kind, message.guild_id)
            && self.sink.knows(&event.channel, &event.sender)
        {
            event.kind = ConversationKind::Group {
                members: self.counts.people(guild, || self.people(guild)).await,
            };
        }
        // Checked last: the member count can take a while.
        if !self.stopping.load(Ordering::SeqCst) {
            self.sink.push(event).await;
        }
    }

    /// Defers a command interaction from a listed sender and pushes the
    /// command as text; the host's reply edits the deferred response.
    async fn command(&self, interaction: &CommandInteraction) {
        let user = &interaction.user;
        let sender = user.id.get().to_string();
        // Strangers get no answer, as with messages; Discord then tells them
        // the application did not respond.
        if user.bot || !self.sink.knows(&self.channel, &sender) {
            return;
        }
        if self.voice_interaction(interaction).await {
            return;
        }
        let Some(text) = commands::text(&interaction.data.name, &interaction.data.options) else {
            return;
        };
        // Discord drops an interaction not acknowledged within three seconds.
        if let Err(error) = interaction.defer(&self.http).await {
            tracing::warn!(channel = %self.channel, error = %domain_error(&error), "cannot defer a command");
            return;
        }
        let handle = interaction.id.to_string();
        self.pending
            .insert(handle.clone(), interaction.token.clone());
        let kind = match interaction.guild_id {
            None => ConversationKind::Direct,
            Some(guild) => ConversationKind::Group {
                members: self.counts.people(guild, || self.people(guild)).await,
            },
        };
        let sender_name = interaction
            .member
            .as_ref()
            .and_then(|member| member.nick.clone())
            .unwrap_or_else(|| user.display_name().to_owned());
        let event = InboundEvent {
            channel: self.channel.clone(),
            conversation: ConversationId::new(interaction.channel_id.get().to_string()),
            kind,
            sender,
            sender_name,
            text,
            modality: Modality::Text,
            voice: None,
            reply_handle: Some(handle),
        };
        if !self.stopping.load(Ordering::SeqCst) {
            self.sink.push(event).await;
        }
    }

    /// Replaces the bot's global commands with the menu, once per adapter.
    async fn register(&self) {
        if self.registered.swap(true, Ordering::SeqCst) {
            return;
        }
        if let Err(error) =
            Command::set_global_commands(&self.http, commands::definitions(self.voice.is_some()))
                .await
        {
            // Typed commands still work; only the menu is missing.
            tracing::warn!(channel = %self.channel, error = %domain_error(&error), "cannot register discord commands");
        }
    }

    /// People in `guild` besides the bot, or `None` when Discord did not say.
    async fn people(&self, guild: GuildId) -> Option<usize> {
        match self.http.get_guild_with_counts(guild).await {
            Ok(guild) => guild.approximate_member_count.map(|total| {
                usize::try_from(total)
                    .unwrap_or(usize::MAX)
                    .saturating_sub(1)
            }),
            Err(error) => {
                tracing::debug!(channel = %self.channel, error = %domain_error(&error), "member count unavailable");
                None
            }
        }
    }
}

#[serenity::async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        if self.stopped(&ctx) {
            return;
        }
        tracing::info!(channel = %self.channel, bot = %ready.user.name, "discord gateway ready");
        // Editing a deferred response is addressed by the application id.
        self.http.set_application_id(ready.application.id);
        let signal = self.ready.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some(signal) = signal {
            // `start` may have given up waiting already; then nobody listens.
            let _ = signal.send(());
        }
        self.register().await;
    }

    /// Every guild, with its voice states, has arrived: the moment to rejoin
    /// the voice rooms saved before a restart.
    async fn cache_ready(&self, ctx: Context, _guilds: Vec<GuildId>) {
        if let Some(hub) = &self.voice
            && !self.stopped(&ctx)
        {
            let hub = hub.clone();
            tokio::spawn(async move { hub.restore().await });
        }
    }

    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Command(command) = interaction
            && !self.stopped(&ctx)
        {
            self.command(&command).await;
        }
    }

    async fn voice_state_update(&self, ctx: Context, old: Option<VoiceState>, new: VoiceState) {
        if let Some(hub) = &self.voice
            && !self.stopped(&ctx)
        {
            hub.on_voice_state(old.as_ref(), &new).await;
        }
    }

    async fn message(&self, ctx: Context, message: Message) {
        if !self.stopped(&ctx) {
            self.forward(&message).await;
        }
    }
}

#[cfg(test)]
#[path = "handler_tests.rs"]
mod tests;
