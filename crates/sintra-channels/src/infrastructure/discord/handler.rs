//! Gateway event handler: forwards messages meant for the assistant to the sink.

use super::error::domain_error;
use super::mapping::{BotIdentity, to_event};
use crate::domain::addressing::GroupAddressing;
use crate::domain::channel::InboundSink;
use crate::domain::event::ConversationKind;
use crate::infrastructure::members::MemberCounts;
use serenity::all::{Context, EventHandler, GuildId, Http, Message, Ready};
use sintra_shared::ChannelId;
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
        let Some(mut event) = to_event(&self.channel, message, &self.me, &self.addressing) else {
            return;
        };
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
        let signal = self.ready.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some(signal) = signal {
            // `start` may have given up waiting already; then nobody listens.
            let _ = signal.send(());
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
