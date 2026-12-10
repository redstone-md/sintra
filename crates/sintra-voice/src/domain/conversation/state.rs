//! The conversation state of one voice room.

use super::policy::{BargeInScope, ConversationPolicy, FollowUpScope};
use sintra_shared::Locale;
use std::time::{Duration, Instant};

/// How long after an interruption a "стоп" still only stops the speech,
/// because the transcript of the words that interrupted arrives late.
const HUSH_GRACE: Duration = Duration::from_secs(4);

/// The person a conversation is with.
#[derive(Debug, Clone, Copy)]
struct Partner {
    user: u64,
    /// End of the follow-up window; `None` while their request is answered,
    /// when speech without the name only counts if it interrupted.
    open_until: Option<Instant>,
}

/// Chat mode: every listed speaker is heard without the name.
#[derive(Debug, Clone, Copy)]
struct Chat {
    last: Instant,
    locale: Locale,
}

/// Who Sintra is talking with in a room, and for how long.
#[derive(Debug, Clone)]
pub struct Conversation {
    policy: ConversationPolicy,
    partner: Option<Partner>,
    chat: Option<Chat>,
    interrupted: Option<Instant>,
}

impl Conversation {
    /// A room nobody talks with yet.
    pub fn new(policy: ConversationPolicy) -> Self {
        Self {
            policy,
            partner: None,
            chat: None,
            interrupted: None,
        }
    }

    /// The settings it runs on.
    pub fn policy(&self) -> &ConversationPolicy {
        &self.policy
    }

    /// `user` asked something: the conversation is now with them, and
    /// anyone else's follow-up window is closed.
    pub fn engage(&mut self, user: u64, now: Instant) {
        self.partner = Some(Partner {
            user,
            open_until: None,
        });
        self.touch_chat(now);
    }

    /// The answer finished: the follow-up window starts now.
    pub fn replied(&mut self, now: Instant) {
        let window = self.window(now);
        if let Some(partner) = self.partner.as_mut()
            && partner.open_until.is_none()
        {
            partner.open_until = window;
        }
        self.touch_chat(now);
    }

    /// `user` talked over a reply: what they said is the next request, so
    /// the window is theirs.
    pub fn interrupt(&mut self, user: u64, now: Instant) {
        self.interrupted = Some(now);
        if let Some(until) = self.window(now) {
            self.partner = Some(Partner {
                user,
                open_until: Some(until),
            });
        }
        self.touch_chat(now);
    }

    /// Whether a phrase from `user` that began at `started` counts as meant
    /// for Sintra without the name.
    pub fn admits(&self, user: u64, started: Instant, now: Instant) -> bool {
        if self.chatting(now) {
            return true;
        }
        self.partner.is_some_and(|p| {
            let theirs = self.policy.follow_up_scope == FollowUpScope::Room || p.user == user;
            theirs && p.open_until.is_some_and(|until| started <= until)
        })
    }

    /// Whether `user` talking over a reply to `answering` stops it.
    pub fn may_barge(&self, user: u64, answering: Option<u64>) -> bool {
        match self.policy.barge_in_scope {
            BargeInScope::Anyone => true,
            BargeInScope::Answered => answering == Some(user),
        }
    }

    /// Whether Sintra was cut off a moment ago.
    pub fn recently_interrupted(&self, now: Instant) -> bool {
        self.interrupted
            .is_some_and(|at| now.saturating_duration_since(at) < HUSH_GRACE)
    }

    /// Ends the follow-up window.
    pub fn close(&mut self) {
        self.partner = None;
    }

    /// Turns chat mode on; replies speak `locale` when it ends by itself.
    pub fn start_chat(&mut self, now: Instant, locale: Locale) {
        self.chat = Some(Chat { last: now, locale });
    }

    /// Turns chat mode off; true if it was on.
    pub fn stop_chat(&mut self) -> bool {
        self.chat.take().is_some()
    }

    /// Whether chat mode is on at `now`.
    pub fn chatting(&self, now: Instant) -> bool {
        self.chat
            .is_some_and(|c| now.saturating_duration_since(c.last) < self.policy.chat_idle)
    }

    /// Ends chat mode after its idle time; returns its language so the room
    /// can say so.
    pub fn expire(&mut self, now: Instant) -> Option<Locale> {
        let chat = self.chat.filter(|_| !self.chatting(now))?;
        self.chat = None;
        Some(chat.locale)
    }

    fn window(&self, now: Instant) -> Option<Instant> {
        (!self.policy.follow_up.is_zero()).then(|| now + self.policy.follow_up)
    }

    fn touch_chat(&mut self, now: Instant) {
        let active = self.chatting(now);
        if active && let Some(chat) = self.chat.as_mut() {
            chat.last = now;
        }
    }
}
