//! The clauses of a room's speech, in the order they are played.

use super::stream::ReplyState;
use sintra_voice::domain::speech::SynthesisId;
use songbird::tracks::TrackHandle;
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Time the engine gets for a reply before its first clause, on top of
/// [`PER_CHAR`]: a cold model load on the Pi takes several seconds.
const GRACE: Duration = Duration::from_secs(20);
/// Synthesis time allowed per character. Piper on a Cortex-A72 speaks a
/// character in well under this; the bound only matters when the engine died.
const PER_CHAR: Duration = Duration::from_millis(60);

/// One clause on its way to the speaker.
pub(super) struct Utterance {
    pub id: SynthesisId,
    pub text: String,
    pub pcm: Vec<i16>,
    /// The voice's native rate, from the engine's first chunk.
    pub sample_rate: u32,
    pub done: bool,
    /// When the clause is given up on if the engine has not finished it.
    /// Clauses are synthesized in order, so each deadline includes the
    /// time of the clauses before it.
    deadline: Instant,
    /// The streamed reply it belongs to, told when the clause starts playing.
    pub reply: Option<Arc<ReplyState>>,
}

/// Speech state of a room.
#[derive(Default)]
pub(super) struct Tts {
    pub pending: VecDeque<Utterance>,
    pub playing: Option<TrackHandle>,
    /// Discord user the speech answers; talking over it interrupts it.
    pub answering: Option<u64>,
}

impl Tts {
    /// Queues a clause; its deadline follows the clauses queued before it.
    pub fn push(
        &mut self,
        id: SynthesisId,
        text: &str,
        reply: Option<Arc<ReplyState>>,
        now: Instant,
    ) {
        let start = self
            .pending
            .back()
            .map_or(now + GRACE, |u| u.deadline.max(now));
        self.pending.push_back(Utterance {
            id,
            text: text.to_owned(),
            pcm: Vec::new(),
            sample_rate: 0,
            done: false,
            deadline: start + PER_CHAR * text.chars().count() as u32,
            reply,
        });
    }

    /// Whether anything is queued or playing.
    pub fn active(&self) -> bool {
        self.playing.is_some() || !self.pending.is_empty()
    }

    /// Marks unfinished clauses done with the audio they have, so playback
    /// moves on; returns their ids for cancelling. `due` limits it to
    /// clauses past their deadline at that instant.
    pub fn give_up(&mut self, due: Option<Instant>) -> Vec<SynthesisId> {
        self.pending
            .iter_mut()
            .filter(|u| !u.done && due.is_none_or(|now| u.deadline <= now))
            .map(|u| {
                u.done = true;
                u.id
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{GRACE, Tts};
    use std::time::{Duration, Instant};

    /// A clause the engine never answers must not block the queue forever.
    #[test]
    fn stale_clauses_are_given_up_and_later_ones_kept() {
        let now = Instant::now();
        let mut tts = Tts::default();
        tts.push(1, "a", None, now - GRACE - Duration::from_secs(1));
        tts.push(2, "b", None, now + Duration::from_secs(30));
        assert_eq!(tts.give_up(Some(now)), [1]);
        assert!(tts.pending[0].done && !tts.pending[1].done);
        assert_eq!(tts.give_up(None), [2], "after a reconnect, everything");
    }
}
