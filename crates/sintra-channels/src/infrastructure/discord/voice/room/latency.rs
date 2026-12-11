//! The voice side of a turn's trace: when the speaker stopped, when the
//! engine ended the turn and gave the text, when the first reply text came
//! and when its first audio played. Also who is talking, for the live feed.

use super::Room;
use serenity::all::UserId;
use sintra_metrics::{Activity, Stage, Trace, emit};
use sintra_voice::domain::speech::{StreamId, TranscriptInfo};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// When a phrase was heard, for the endpoint and STT stages.
#[derive(Debug, Clone, Copy)]
pub(super) struct Heard {
    /// End of speech: the start of the end-of-turn silence.
    speech_end: Instant,
    /// The engine ended the turn.
    decided: Instant,
    /// The final text arrived.
    at: Instant,
}

impl Heard {
    /// Times of a final that arrived at `at`, after `end_of_turn` of silence.
    pub fn new(at: Instant, info: &TranscriptInfo, end_of_turn: Duration) -> Self {
        let decided = at
            .checked_sub(Duration::from_millis(info.decode_ms.into()))
            .unwrap_or(at);
        let speech_end = decided.checked_sub(end_of_turn).unwrap_or(decided);
        Self {
            speech_end,
            decided,
            at,
        }
    }

    /// Adds the stages before the agent turn to the current trace.
    pub fn record(&self) {
        if let Some(trace) = Trace::current() {
            trace.record(Stage::Endpoint, None, self.speech_end, self.decided);
            trace.record(Stage::Stt, None, self.decided, self.at);
        }
    }
}

/// The reply's first text and first audio, against the turn's trace.
pub(crate) struct TurnTiming {
    trace: Option<Trace>,
    first_text: OnceLock<Instant>,
    first_audio: OnceLock<()>,
}

impl Default for TurnTiming {
    /// Joins the trace of the turn opening the reply.
    fn default() -> Self {
        Self {
            trace: Trace::current(),
            first_text: OnceLock::new(),
            first_audio: OnceLock::new(),
        }
    }
}

impl TurnTiming {
    /// Reply text arrived from the model.
    pub fn text(&self) {
        let _ = self.first_text.set(Instant::now());
    }

    /// A clause started playing; the first one ends synthesis and starts
    /// playback, which lasts until the trace finishes.
    pub fn audio(&self) {
        if self.first_audio.set(()).is_err() {
            return;
        }
        let Some(trace) = &self.trace else {
            return;
        };
        let now = Instant::now();
        let from = self.first_text.get().copied().unwrap_or(now);
        trace.record(Stage::Synthesis, None, from, now);
        trace.open(Stage::Playback);
    }
}

impl Room {
    /// The room's id in the live feed.
    pub(super) fn feed_id(&self) -> String {
        self.channel.get().to_string()
    }

    /// Music started or stopped, for the live feed.
    pub(super) fn music_activity(&self, playing: bool) {
        emit(Activity::Music {
            room: self.feed_id(),
            playing,
        });
    }

    /// Voice activity of a speaker's stream, for the live feed.
    pub(super) fn on_activity(&self, stream: StreamId, speaking: bool) {
        let Some(user) = self.speakers().by_stream(stream).map(|(user, _)| user) else {
            return;
        };
        emit(Activity::Speaking {
            room: self.feed_id(),
            speaker: self.live.display_name(self.guild, UserId::new(user)),
            speaking,
        });
    }
}
