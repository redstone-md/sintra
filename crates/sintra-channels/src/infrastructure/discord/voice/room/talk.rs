//! The room's side of a conversation: the reply being thought out or
//! spoken, interruptions, and chat mode running out.

use super::Room;
use super::stream::ReplyState;
use sintra_voice::{Conversation, ConversationNotice, ConversationPolicy};
use std::sync::{Arc, MutexGuard};
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

/// How long a request cut off before anything was said is kept, to be
/// joined to the same person's next phrase ("какая погода… в Москве").
const CARRY_FOR: Duration = Duration::from_secs(30);

/// A request sent for an agent turn.
struct Asked {
    user: u64,
    text: String,
    at: Instant,
}

/// The agent turn whose reply the room streams.
struct ActiveTurn {
    id: u64,
    user: u64,
    cancel: CancellationToken,
    state: Arc<ReplyState>,
    request: Option<String>,
}

/// Conversation state of a room.
pub(super) struct Talk {
    pub conversation: Conversation,
    turn: Option<ActiveTurn>,
    asked: Option<Asked>,
    carry: Option<Asked>,
    turns: u64,
}

impl Talk {
    pub fn new(policy: ConversationPolicy) -> Self {
        Self {
            conversation: Conversation::new(policy),
            turn: None,
            asked: None,
            carry: None,
            turns: 0,
        }
    }
}

impl Room {
    pub(super) fn talk(&self) -> MutexGuard<'_, Talk> {
        self.talk.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// The person being answered, while the reply is thought out or spoken.
    pub(super) fn answering(&self) -> Option<u64> {
        self.speaking_to()
            .or_else(|| self.talk().turn.as_ref().map(|t| t.user))
    }

    /// Whether `user` talking over the reply stops it: per `barge_in_scope`
    /// while it is spoken, and only its asker while it is thought out, who
    /// is then most likely finishing their sentence.
    pub(super) fn may_interrupt(&self, user: u64) -> bool {
        match self.speaking_to() {
            Some(to) => self.talk().conversation.may_barge(user, Some(to)),
            None => self.talk().turn.as_ref().is_some_and(|t| t.user == user),
        }
    }

    /// Stops the reply at once: speech, queued clauses and the agent turn.
    /// What `user` says next is the next request, without the name.
    pub(super) async fn interrupt(&self, user: u64) {
        let now = Instant::now();
        {
            let mut talk = self.talk();
            if let Some(turn) = talk.turn.take() {
                turn.state.interrupt();
                turn.cancel.cancel();
                if turn.user == user && turn.state.heard_nothing() {
                    talk.carry = turn.request.map(|text| Asked {
                        user,
                        text,
                        at: now,
                    });
                }
            }
            talk.conversation.interrupt(user, now);
        }
        tracing::debug!(guild = %self.guild, "barge-in: the reply was interrupted");
        self.stop_speaking().await;
    }

    /// The request to send for `user`: joined to the one they cut off
    /// before its reply began.
    pub(super) fn ask(&self, user: u64, text: String) -> String {
        let now = Instant::now();
        let mut talk = self.talk();
        let text = match talk.carry.take() {
            Some(c) if c.user == user && now.duration_since(c.at) < CARRY_FOR => {
                format!("{} {text}", c.text)
            }
            _ => text,
        };
        talk.asked = Some(Asked {
            user,
            text: text.clone(),
            at: now,
        });
        text
    }

    pub(super) fn begin_turn(
        &self,
        user: u64,
        cancel: CancellationToken,
        state: Arc<ReplyState>,
    ) -> u64 {
        let mut talk = self.talk();
        talk.turns += 1;
        let id = talk.turns;
        let request = talk.asked.take().filter(|a| a.user == user).map(|a| a.text);
        talk.turn = Some(ActiveTurn {
            id,
            user,
            cancel,
            state,
            request,
        });
        id
    }

    /// The reply of turn `id` was fully handed to speech.
    pub(super) fn end_turn(&self, id: u64) {
        {
            let mut talk = self.talk();
            if talk.turn.as_ref().is_some_and(|t| t.id == id) {
                talk.turn = None;
            }
        }
        if !self.tts().active() {
            self.speech_ended();
        }
    }

    /// Nothing is left to say: the follow-up window starts, unless a
    /// reply is still being written.
    pub(super) fn speech_ended(&self) {
        let mut talk = self.talk();
        if talk.turn.is_none() {
            talk.conversation.replied(Instant::now());
        }
    }

    /// Ends chat mode when everyone left or it was quiet too long.
    pub(super) async fn expire_chat(&self) {
        let now = Instant::now();
        let chatting = self.talk().conversation.chatting(now);
        if chatting && self.live.humans_in(self.guild, self.channel).is_empty() {
            self.talk().conversation.stop_chat();
            return;
        }
        let ended = self.talk().conversation.expire(now);
        if let Some(locale) = ended {
            let line = ConversationNotice::ChatIdle.text(locale);
            self.say(line, locale, None).await;
        }
    }
}
