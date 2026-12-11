//! One job of a conversation: a command or an agent turn, and its reply.

use super::{ChannelHost, Job};
use crate::application::commands::CommandOutput;
use crate::domain::command::Command;
use crate::domain::notice::Notice;
use sintra_agent::{MAX_MESSAGE_CHARS, TurnError};
use sintra_channels::{InboundEvent, Modality, OutboundMessage};
use sintra_identity::Assurance;
use sintra_llm::{Message, ProviderChain};
use sintra_metrics::{InFlight, Stage, Trace};
use sintra_shared::Origin;
use sintra_tools::ToolContext;
use sintra_voice::strip_markup;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How often the typing indicator is renewed; platforms drop it after about five seconds.
const TYPING_EVERY: Duration = Duration::from_secs(4);
/// Longest wait for one reply to be delivered, so a stalled send cannot
/// hold its conversation's lane.
const REPLY_TIMEOUT: Duration = Duration::from_secs(60);

impl ChannelHost {
    pub(super) async fn turn(&self, job: Job) {
        let Job {
            principal,
            event,
            proactive,
            arrived,
        } = job;
        let text = event.text.trim();
        let length = text.chars().count();
        if !proactive && (length == 0 || length > MAX_MESSAGE_CHARS) {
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
        let ctx = ToolContext {
            principal,
            assurance: Assurance::Account,
            audience: event.audience(),
            origin: Some(Origin {
                channel: event.channel.clone(),
                conversation: event.conversation.clone(),
                sender: event.sender.clone(),
                voice: event
                    .reply_handle
                    .clone()
                    .filter(|_| event.modality == Modality::Voice),
            }),
            conversation: Some(key.clone()),
        };
        let skill_turn = Command::skill_turn(text).filter(|_| !proactive);
        // Phrases of others batched with this one need the agent's answer too.
        let alone = event.voice.as_ref().is_none_or(|v| v.earlier.is_empty());
        // A timer phrase is answered at once, unless a skill was asked for.
        if !proactive
            && alone
            && skill_turn.is_none()
            && let Some(reply) = self.quick_timer(&ctx, text).await
        {
            self.note_quick(&event, &reply);
            self.reply(&event, reply).await;
            return;
        }
        let text = skill_turn.as_deref().unwrap_or(text);
        let command = Command::parse(text).filter(|_| !proactive);
        let output = match command {
            Some(command) if command.is_immediate() => {
                if command == Command::Stop {
                    let dropped = self.inner.lanes.clear_waiting(&key);
                    if dropped > 0 {
                        tracing::info!(%key, dropped, "dropped waiting messages on /stop");
                    }
                }
                Some(self.inner.commands.execute(&command, &key, &ctx).await)
            }
            command => {
                // Never closed, so acquiring cannot fail.
                let slot = self.inner.turns.acquire().await;
                let running = InFlight::enter("host.turns_running");
                let typing = self.show_typing(&event);
                let output = match command {
                    Some(command) => Some(self.inner.commands.execute(&command, &key, &ctx).await),
                    None => {
                        let voice = event.modality == Modality::Voice;
                        let trace = Trace::begin(event.channel.as_str(), voice);
                        trace.record(Stage::Queue, None, arrived, Instant::now());
                        trace
                            .scope(self.run_turn(&key, &ctx, &event, proactive))
                            .await
                    }
                };
                drop(running);
                typing.abort();
                // Delivery needs no slot; a slow send must not hold up other conversations.
                drop(slot);
                output
            }
        };
        if let Some(output) = output {
            self.deliver(&event, output).await;
        }
    }

    /// Runs the agent and saves the history. A cancelled turn says nothing;
    /// `None` when a voice room already got the reply as it was written.
    async fn run_turn(
        &self,
        key: &str,
        ctx: &ToolContext,
        event: &InboundEvent,
        proactive: bool,
    ) -> Option<CommandOutput> {
        let commands = &self.inner.commands;
        let (mut history, loaded) = match commands.load_history(key).await {
            Ok(history) => (history, true),
            Err(error) => {
                tracing::warn!(%key, %error, "starting without history");
                (Vec::new(), false)
            }
        };
        let guard = commands.begin_turn(key);
        let chain = commands.chain(key);
        let text = event.text.trim();
        let (result, spoken) = match event.modality {
            Modality::Voice => {
                let mut spoken = self.spoken(event, guard.token(), proactive).await;
                let result = spoken
                    .run(commands.agent(), &chain, ctx, &mut history, guard.token())
                    .await;
                (result, Some(spoken))
            }
            Modality::Text => {
                let agent = commands.agent();
                let token = guard.token();
                let result = agent
                    .run_until_cancelled(&chain, ctx, &mut history, text, None, token)
                    .await;
                (result, None)
            }
        };
        drop(guard);
        let voice = spoken.is_some();
        let output = match result {
            Ok(reply) => {
                // Saving would replace the unread conversation with this turn alone.
                self.save(key, ctx, &chain, history, loaded).await;
                commands
                    .share_turn(key, ctx, voice, text, &reply.reply)
                    .await;
                CommandOutput::Answer(reply)
            }
            Err(TurnError::Cancelled) => {
                if let Some(heard) = spoken.as_ref().and_then(|s| s.interrupted(&mut history)) {
                    let heard_chars = heard.chars().count();
                    tracing::debug!(%key, heard_chars, "keeping an interrupted reply");
                    self.save(key, ctx, &chain, history, loaded).await;
                    commands.share_turn(key, ctx, voice, text, &heard).await;
                }
                CommandOutput::Cancelled
            }
            Err(TurnError::Provider(error)) => {
                tracing::warn!(%key, kind = error.kind(), "no provider answered");
                CommandOutput::Reply(Notice::LlmUnavailable.text(ctx.principal.locale))
            }
        };
        match spoken {
            Some(spoken) => spoken.deliver(output),
            None => Some(output),
        }
    }

    async fn save(
        &self,
        key: &str,
        ctx: &ToolContext,
        chain: &Arc<ProviderChain>,
        history: Vec<Message>,
        loaded: bool,
    ) {
        let commands = &self.inner.commands;
        if !loaded {
            tracing::warn!(%key, "not saving: the stored history could not be read");
        } else if let Err(error) = commands
            .save_history(key, ctx, chain.clone(), history)
            .await
        {
            tracing::warn!(%key, %error, "cannot save the history");
        }
    }

    async fn deliver(&self, event: &InboundEvent, output: CommandOutput) {
        let text = match output {
            CommandOutput::Reply(text) => text,
            CommandOutput::Answer(reply) => reply.reply,
            CommandOutput::Cancelled => return,
        };
        // Expressive tags are for the voice room; a screen shows the words.
        let text = match event.modality {
            Modality::Text => strip_markup(&text),
            Modality::Voice => text,
        };
        if !text.trim().is_empty() {
            self.reply(event, text).await;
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

    pub(super) async fn reply(&self, event: &InboundEvent, text: String) {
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
