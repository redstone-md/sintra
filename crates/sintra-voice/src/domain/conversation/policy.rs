//! How long and with whom a conversation stays open, and who may interrupt.

use std::time::Duration;

/// The audio tick barge-in is counted in: one Discord packet.
const TICK: Duration = Duration::from_millis(20);

/// Who may go on talking without the name after a reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FollowUpScope {
    /// Only the person Sintra answered.
    #[default]
    Speaker,
    /// Anyone listed in the room.
    Room,
}

/// Whose voice over a reply stops it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BargeInScope {
    /// Only the person being answered.
    Answered,
    /// Anyone listed in the room.
    #[default]
    Anyone,
}

/// The tunable parts of a voice conversation, from `[voice]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConversationPolicy {
    /// How long after a reply the conversation stays open without the name;
    /// zero turns follow-ups off.
    pub follow_up: Duration,
    /// Who the follow-up window is open to.
    pub follow_up_scope: FollowUpScope,
    /// Silence after which chat mode ends by itself.
    pub chat_idle: Duration,
    /// Whose voice over a reply stops it.
    pub barge_in_scope: BargeInScope,
    /// How long someone must talk over a reply to stop it.
    pub barge_in: Duration,
}

impl ConversationPolicy {
    /// Loud 20 ms ticks in a row that count as talking over a reply.
    pub fn barge_ticks(&self) -> u32 {
        (self.barge_in.as_millis() / TICK.as_millis()).max(1) as u32
    }
}

impl Default for ConversationPolicy {
    fn default() -> Self {
        Self {
            follow_up: Duration::from_secs(8),
            follow_up_scope: FollowUpScope::default(),
            chat_idle: Duration::from_secs(3 * 60),
            barge_in_scope: BargeInScope::default(),
            barge_in: Duration::from_millis(300),
        }
    }
}
