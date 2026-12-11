//! The room's side of a conversation: the reply being thought out or
//! spoken, interruptions, and chat mode running out.

use super::Room;
use super::latency::Heard;
use super::stream::ReplyState;
use sintra_voice::domain::speech::StreamId;
use sintra_voice::{Conversation, ConversationNotice, ConversationPolicy, is_speech};
use std::sync::{Arc, MutexGuard};
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

/// How long a request cut off before anything was said is kept, to be
/// joined to the same person's next phrase ("какая погода… в Москве").
const CARRY_FOR: Duration = Duration::from_secs(30);

/// How long a loud stretch counts toward a one-word interruption.
const LOUD_FOR: Duration = Duration::from_secs(3);

/// People in a room, besides bots, from which side talk no longer
/// interrupts a reply.
const GROUP: usize = 3;

/// A request sent for an agent turn.
struct Asked {
    user: u64,
    text: String,
    at: Instant,
    /// Timing of the phrase, for the turn's trace; none for a carried part.
    heard: Option<Heard>,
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
    /// The last person heard loudly over the reply, and when.
    loud: Option<(u64, Instant)>,
    turns: u64,
}

impl Talk {
    pub fn new(policy: ConversationPolicy) -> Self {
        Self {
            conversation: Conversation::new(policy),
            turn: None,
            asked: None,
            carry: None,
            loud: None,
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

    /// Marks `user` as talking loudly over the reply.
    pub(super) fn loud(&self, user: u64, now: Instant) {
        self.talk().loud = Some((user, now));
    }

    /// A partial transcript during the reply: words from someone who may
    /// interrupt stop it. Noise never gets here as words; one short word
    /// also needs the person to have been loud just before.
    pub(super) async fn on_partial(&self, stream: StreamId, text: &str) {
        if self.answering().is_none() || !is_speech(text) {
            return;
        }
        let Some(user) = self.speakers().by_stream(stream).map(|(user, _)| user) else {
            return;
        };
        if !self.may_interrupt(user) {
            return;
        }
        // In a group people talk to each other over the reply; only the
        // person answered stops it with any words, others by calling
        // Sintra or saying stop, or one side remark would cut it off.
        let answered = self.answering() == Some(user);
        if !answered && self.audience() >= GROUP && !self.settings.router.stops_reply(text) {
            return;
        }
        let words = text.split_whitespace().count();
        let loud = self
            .talk()
            .loud
            .is_some_and(|(who, at)| who == user && at.elapsed() < LOUD_FOR);
        if words >= 2 || loud {
            tracing::debug!(guild = %self.guild, words, loud, "barge-in: words over the reply");
            self.interrupt(user).await;
        }
    }

    /// Stops the reply at once: speech, queued clauses and the agent turn.
    /// What `user` says next is the next request, without the name.
    pub(super) async fn interrupt(&self, user: u64) {
        let now = Instant::now();
        {
            let mut talk = self.talk();
            if let Some(turn) = talk.turn.take() {
                // Decided before the cancel: the host reads it as soon as
                // the turn ends. A request someone else cut off stays in
                // the history for the next turn to see.
                if turn.user == user && turn.state.heard_nothing() {
                    talk.carry = turn.request.map(|text| Asked {
                        user,
                        text,
                        at: now,
                        heard: None,
                    });
                    if talk.carry.is_some() {
                        turn.state.carry();
                    }
                }
                turn.state.interrupt();
                turn.cancel.cancel();
            }
            talk.loud = None;
            talk.conversation.interrupt(user, now);
        }
        tracing::debug!(guild = %self.guild, "barge-in: the reply was interrupted");
        self.stop_speaking().await;
    }

    /// The request to send for `user`: joined to the one they cut off
    /// before its reply began.
    pub(super) fn ask(&self, user: u64, text: String, heard: Heard) -> String {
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
            heard: Some(heard),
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
        let request = talk.asked.take().filter(|a| a.user == user).map(|a| {
            if let Some(heard) = a.heard {
                heard.record();
            }
            a.text
        });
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
