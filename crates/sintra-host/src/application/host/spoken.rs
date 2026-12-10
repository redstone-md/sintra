//! Voice turns: the speaker's name on the request, the reply streamed to
//! the voice room as it is written, and a reply cut off by a listener kept
//! in the history as far as it was heard.

use super::ChannelHost;
use crate::application::commands::CommandOutput;
use sintra_agent::{Agent, AgentEvent, AgentReply, TurnError, record_interrupted};
use sintra_channels::{InboundEvent, ReplyStream};
use sintra_llm::{Message, ProviderChain};
use sintra_tools::ToolContext;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

/// One spoken turn.
pub(super) struct SpokenTurn {
    /// "[Alex] what is the time": several people share a room's history.
    request: String,
    /// The voice room's stream, when the channel speaks while the model writes.
    stream: Option<Arc<dyn ReplyStream>>,
}

impl ChannelHost {
    /// Prepares a voice turn; the channel may cancel it through `cancel`.
    pub(super) async fn spoken(
        &self,
        event: &InboundEvent,
        cancel: &CancellationToken,
    ) -> SpokenTurn {
        let channel = self.inner.channels.get(&event.channel);
        let stream = match (channel, event.reply_handle.as_deref()) {
            (Some(channel), Some(handle)) => channel.reply_stream(handle, cancel.clone()).await,
            _ => None,
        };
        SpokenTurn {
            request: format!("[{}] {}", event.sender_name.trim(), event.text.trim()),
            stream,
        }
    }
}

impl SpokenTurn {
    /// Runs the agent with the spoken style, passing text to the stream.
    pub(super) async fn run(
        &mut self,
        agent: &Agent,
        chain: &ProviderChain,
        ctx: &ToolContext,
        history: &mut Vec<Message>,
        cancel: &CancellationToken,
    ) -> Result<AgentReply, TurnError> {
        let stream = self.stream.clone();
        let observer = move |event: AgentEvent| {
            if let (Some(stream), AgentEvent::TextDelta { text }) = (&stream, event) {
                stream.delta(&text);
            }
        };
        agent
            .run_spoken(chain, ctx, history, &self.request, &observer, cancel)
            .await
    }

    /// After a cancelled turn: records what the listener heard before they
    /// cut it off, and returns its length; `None` when nothing was heard.
    pub(super) fn interrupted(&self, history: &mut Vec<Message>) -> Option<usize> {
        let heard = self.stream.as_ref()?.heard()?;
        if heard.trim().is_empty() {
            return None;
        }
        record_interrupted(history, &self.request, &heard);
        Some(heard.chars().count())
    }

    /// Hands the outcome to the stream; returns it when there is none and
    /// the reply goes out whole.
    pub(super) fn deliver(self, output: CommandOutput) -> Option<CommandOutput> {
        let Some(stream) = self.stream else {
            return Some(output);
        };
        match output {
            CommandOutput::Answer(reply) => stream.finish(&reply.reply),
            CommandOutput::Reply(text) => stream.finish(&text),
            CommandOutput::Cancelled => {}
        }
        None
    }
}
