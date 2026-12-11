//! Phrases answered without the LLM: timer phrases, typed or spoken
//! ("поставь таймер на 5 минут", "cancel the timer"), and the history note
//! every such answer leaves for the conversation's next turn.

use super::ChannelHost;
use crate::domain::speaker_labels::SpeakerLabels;
use sintra_channels::{InboundEvent, Modality, RoomMember};
use sintra_scheduler::TimerAction;
use sintra_tools::ToolContext;
use sintra_voice::{TimerGrammar, TimerIntent};

impl ChannelHost {
    /// The reply to a timer phrase, or `None` when `text` is not one or the
    /// scheduler is off; the agent then gets the message.
    pub(super) async fn quick_timer(&self, ctx: &ToolContext, text: &str) -> Option<String> {
        let scheduler = self.inner.commands.scheduler()?;
        if !scheduler.settings().enabled {
            return None;
        }
        let action = match TimerGrammar.parse(text)? {
            TimerIntent::Set { seconds, name } => TimerAction::Set { seconds, name },
            TimerIntent::Remaining => TimerAction::Remaining,
            TimerIntent::Cancel { name } => TimerAction::Cancel { name },
        };
        Some(scheduler.timer(&ctx.requester(), action).await)
    }

    /// Notes `event` and its `reply` for the next turn of its conversation,
    /// a voice phrase under its speaker's label as voice turns write it.
    pub(super) fn note_quick(&self, event: &InboundEvent, reply: &str) {
        let key = Self::history_key(&event.channel, &event.conversation);
        let request = match event.modality {
            Modality::Text => event.text.trim().to_owned(),
            Modality::Voice => {
                let speaker = RoomMember {
                    sender: event.sender.clone(),
                    name: event.sender_name.clone(),
                };
                let labels = SpeakerLabels::new(&self.inner.directory, &event.channel, [&speaker]);
                format!("[{}] {}", labels.of(&event.sender), event.text.trim())
            }
        };
        self.inner
            .commands
            .note_quick_command(&key, &request, reply);
    }
}
