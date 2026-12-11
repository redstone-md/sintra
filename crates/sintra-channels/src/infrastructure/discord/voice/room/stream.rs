//! An agent reply spoken while the model writes it: each sentence is sent
//! to synthesis as soon as it is complete.

use super::Room;
use super::latency::TurnTiming;
use crate::domain::stream::ReplyStream;
use sintra_shared::Locale;
use sintra_voice::{ClauseSplitter, Markup, VoiceStyle, strip_markup};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio_util::sync::CancellationToken;

/// What became of a streamed reply: the clauses that started playing, and
/// whether a listener cut it off.
#[derive(Default)]
pub(crate) struct ReplyState {
    heard: Mutex<String>,
    interrupted: AtomicBool,
    /// Created with the reply, inside the host's turn, so it joins its trace.
    pub timing: TurnTiming,
    /// The asker cut it off before it began; the room joins the request to
    /// their next phrase, so the host must not keep it as well.
    carried: AtomicBool,
}

impl ReplyState {
    /// A clause started playing.
    pub fn hear(&self, clause: &str) {
        let mut heard = self.heard.lock().unwrap_or_else(|p| p.into_inner());
        if heard.is_empty() {
            self.timing.audio();
        } else {
            heard.push(' ');
        }
        heard.push_str(clause);
    }

    /// A listener talked over the reply.
    pub fn interrupt(&self) {
        self.interrupted.store(true, Ordering::SeqCst);
    }

    /// The request goes on with the asker's next phrase. Set before
    /// [`interrupt`](Self::interrupt), which the host reacts to.
    pub fn carry(&self) {
        self.carried.store(true, Ordering::SeqCst);
    }

    pub fn interrupted(&self) -> bool {
        self.interrupted.load(Ordering::SeqCst)
    }

    /// Whether no clause has started playing yet.
    pub fn heard_nothing(&self) -> bool {
        self.heard
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_empty()
    }
}

enum Piece {
    Text(String),
    End(String),
}

/// The [`ReplyStream`] a voice room hands the host for one agent turn.
pub(crate) struct SpokenReply {
    pieces: UnboundedSender<Piece>,
    state: Arc<ReplyState>,
}

impl ReplyStream for SpokenReply {
    fn delta(&self, text: &str) {
        let _ = self.pieces.send(Piece::Text(text.to_owned()));
    }

    fn finish(&self, reply: &str) {
        let _ = self.pieces.send(Piece::End(reply.to_owned()));
    }

    fn heard(&self) -> Option<String> {
        let kept = self.state.interrupted() && !self.state.carried.load(Ordering::SeqCst);
        kept.then(|| {
            self.state
                .heard
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .clone()
        })
    }
}

impl Room {
    /// Opens the spoken reply to `user`; talking over it fires `cancel`.
    pub(crate) fn open_reply(&self, user: u64, cancel: CancellationToken) -> SpokenReply {
        let state = Arc::new(ReplyState::default());
        let turn = self.begin_turn(user, cancel, state.clone());
        let (pieces, received) = unbounded_channel();
        tokio::spawn(speak(self.me.clone(), turn, user, received, state.clone()));
        SpokenReply { pieces, state }
    }
}

/// Speaks the pieces of one reply clause by clause, until it ends or a
/// listener interrupts it. Without a speech engine the whole reply goes to
/// the person privately instead.
async fn speak(
    room: Weak<Room>,
    turn: u64,
    user: u64,
    mut pieces: UnboundedReceiver<Piece>,
    state: Arc<ReplyState>,
) {
    let mut splitter = ClauseSplitter::default();
    let mut markup = Markup::default();
    let mut written = String::new();
    let mut locale = None;
    let mut style = None;
    let mut unspoken = false;
    while let Some(piece) = pieces.recv().await {
        let Some(room) = room.upgrade() else {
            return;
        };
        if state.interrupted() {
            break;
        }
        let (clauses, end) = match piece {
            Piece::Text(text) => {
                state.timing.text();
                written.push_str(&text);
                (splitter.push(&text), false)
            }
            // A reply nothing was streamed for (a notice, or a provider
            // answering in one piece) is spoken whole.
            Piece::End(reply) if written.is_empty() => {
                written = reply;
                let mut clauses = splitter.push(&written);
                clauses.extend(splitter.finish());
                (clauses, true)
            }
            Piece::End(_) => (splitter.finish().into_iter().collect(), true),
        };
        for clause in clauses {
            let locale = *locale.get_or_insert_with(|| Locale::detect(&strip_markup(&clause)));
            if !unspoken {
                if style.is_none() {
                    style = Some(room.voice_style(locale, Some(user)).await);
                }
                let style = style.get_or_insert_with(VoiceStyle::default);
                let to = (Some(user), Some(state.clone()));
                let queued = room.speak_marked(&clause, &mut markup, locale, style, to);
                unspoken = queued.await.is_err();
            }
        }
        if end {
            if unspoken {
                room.send_privately(&strip_markup(&written), Some(user))
                    .await;
            }
            room.end_turn(turn);
            return;
        }
    }
    // Interrupted, or the turn was cancelled and the stream dropped.
    if let Some(room) = room.upgrade() {
        room.end_turn(turn);
    }
}
