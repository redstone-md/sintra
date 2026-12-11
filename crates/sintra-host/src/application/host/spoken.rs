//! Voice turns: each phrase under its speaker's name, who is in the room,
//! the reply streamed to the voice room as it is written, and a reply cut
//! off by a listener kept in the history as far as it was heard.

use super::ChannelHost;
use crate::application::commands::CommandOutput;
use crate::domain::speaker_labels::SpeakerLabels;
use sintra_agent::{Agent, AgentEvent, AgentReply, SpokenRequest, TurnError, record_interrupted};
use sintra_channels::{InboundEvent, ReplyStream, RoomMember};
use sintra_llm::{Message, ProviderChain};
use sintra_tools::ToolContext;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

/// One spoken turn.
pub(super) struct SpokenTurn {
    /// "[Alex] what is the time", a line per phrase: several people share a
    /// room's history, and phrases said while Sintra was busy come along.
    request: String,
    /// The lines of the phrases before the speaker's own, if any.
    earlier: Option<String>,
    /// Who is in the room and who speaks now, for the system prompt.
    room: String,
    /// The voice room's stream, when the channel speaks while the model writes.
    stream: Option<Arc<dyn ReplyStream>>,
}

impl ChannelHost {
    /// Prepares a voice turn; the channel may cancel it through `cancel`.
    /// A `proactive` turn keeps its sender name ("watch #3"), so the
    /// history shows nobody in the room said it.
    pub(super) async fn spoken(
        &self,
        event: &InboundEvent,
        cancel: &CancellationToken,
        proactive: bool,
    ) -> SpokenTurn {
        let channel = self.inner.channels.get(&event.channel);
        let stream = match (channel, event.reply_handle.as_deref()) {
            (Some(channel), Some(handle)) => channel.reply_stream(handle, cancel.clone()).await,
            _ => None,
        };
        let speaker = RoomMember {
            sender: event.sender.clone(),
            name: event.sender_name.clone(),
        };
        let (present, earlier) = event
            .voice
            .as_ref()
            .map(|v| (v.present.as_slice(), v.earlier.as_slice()))
            .unwrap_or_default();
        let members = present
            .iter()
            .chain(earlier.iter().map(|line| &line.speaker))
            .chain((!proactive).then_some(&speaker));
        let labels = SpeakerLabels::new(&self.inner.directory, &event.channel, members);
        let speaking = if proactive {
            event.sender_name.trim().to_owned()
        } else {
            labels.of(&event.sender)
        };
        let line = |label: &str, text: &str| format!("[{label}] {}", text.trim());
        let earlier: Vec<String> = earlier
            .iter()
            .map(|l| line(&labels.of(&l.speaker.sender), &l.text))
            .collect();
        let own = line(&speaking, &event.text);
        let request = earlier.iter().chain([&own]).cloned().collect::<Vec<_>>();
        let room = match present
            .iter()
            .map(|m| labels.of(&m.sender))
            .collect::<Vec<_>>()
        {
            names if names.is_empty() => format!("Speaking now: {speaking}."),
            names => format!(
                "People in the voice room now: {}. Speaking now: {speaking}.",
                names.join(", ")
            ),
        };
        SpokenTurn {
            request: request.join("\n"),
            earlier: (!earlier.is_empty()).then(|| earlier.join("\n")),
            room,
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
        let request = SpokenRequest {
            text: &self.request,
            room: Some(&self.room),
        };
        agent
            .run_spoken(chain, ctx, history, request, &observer, cancel)
            .await
    }

    /// After a cancelled turn: records the request with what the listeners
    /// heard before someone cut it off, possibly nothing, so the next turn
    /// knows it is unanswered; returns what was heard. When the asker cut
    /// it off and the room carries their words to their next phrase, only
    /// the other people's phrases are kept. `None` when nothing was kept.
    pub(super) fn interrupted(&self, history: &mut Vec<Message>) -> Option<String> {
        let heard = self.stream.as_ref().and_then(|s| s.heard());
        let (request, heard) = match (heard, &self.earlier) {
            (Some(heard), _) => (&self.request, heard),
            (None, Some(earlier)) => (earlier, String::new()),
            (None, None) => return None,
        };
        record_interrupted(history, request, &heard);
        Some(heard)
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
