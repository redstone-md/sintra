//! Timer phrases answered without the LLM, typed or spoken: "поставь
//! таймер на 5 минут", "сколько осталось на таймере", "cancel the timer".

use super::ChannelHost;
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
}
