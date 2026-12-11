//! Who is talking: each Discord user's audio stream, and the streams that
//! still name their speaker after they ended.

use super::ssrcs::Ssrcs;
use sintra_voice::SpeakerPipeline;
use sintra_voice::domain::speech::{FRAME_SAMPLES, StreamId};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Margin on top of the configured end-of-turn silence for the silence tail:
/// Silero's window and the speech padding need about this much more audio
/// before the engine's VAD reports the turn over.
pub(crate) const TAIL_MARGIN: Duration = Duration::from_millis(700);
/// Ticks of loud audio that count as talking over the assistant unless
/// `[voice] barge_in_ms` says otherwise: 300 ms.
pub(super) const BARGE_TICKS: u32 = 15;
/// RMS above which a 20 ms packet counts as speech for barge-in.
const LOUD_RMS: f64 = 1_500.0;
/// How long a bare name or wake word keeps the speaker's next phrase addressed.
pub(super) const ARMED_FOR: Duration = Duration::from_secs(8);
/// Wait before asking the engine again for a stream it refused or lost.
const RETRY_AFTER: Duration = Duration::from_secs(30);
/// Silence after which a speaker's stream is closed to free an engine slot;
/// it is opened again on their next packet.
const IDLE_CLOSE: Duration = Duration::from_secs(5 * 60);

/// Whether the engine has a stream for the speaker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StreamState {
    Open,
    /// Closed by the core after a long silence.
    Closed,
    /// Refused or lost by the engine; no audio is sent until `retry_at`.
    Failed {
        retry_at: Instant,
    },
}

/// One person's audio stream.
pub(super) struct Speaker {
    pub stream: StreamId,
    /// Whether `acl.toml` lists them; unknown speakers are never streamed.
    pub allowed: bool,
    pub armed_until: Option<Instant>,
    pipeline: Option<SpeakerPipeline>,
    last_voice: Option<Instant>,
    loud: u32,
    /// Loud ticks in a row that interrupt a reply.
    barge_ticks: u32,
    /// Silence sent after the last packet so the engine's VAD sees the end
    /// of the turn: Discord sends nothing while a person is quiet.
    tail: Duration,
    /// The last packet, for closing the stream of someone long silent.
    heard: Instant,
    state: StreamState,
}

impl Speaker {
    pub fn new(stream: StreamId, allowed: bool, tail: Duration, now: Instant) -> Self {
        Self {
            stream,
            allowed,
            armed_until: None,
            pipeline: allowed.then(SpeakerPipeline::new).and_then(Result::ok),
            last_voice: None,
            loud: 0,
            barge_ticks: BARGE_TICKS,
            tail,
            heard: now,
            state: StreamState::Open,
        }
    }

    /// Sets how many loud ticks in a row interrupt a reply.
    pub fn with_barge_ticks(mut self, ticks: u32) -> Self {
        self.barge_ticks = ticks.max(1);
        self
    }

    /// Feeds one packet; returns the frames to send and whether this packet
    /// completed a run of loud ticks long enough to interrupt speech.
    pub fn hear(&mut self, stereo: &[i16], now: Instant) -> (Vec<Vec<i16>>, bool) {
        self.heard = now;
        self.loud = if rms(stereo) > LOUD_RMS {
            self.loud + 1
        } else {
            0
        };
        let barge = self.loud == self.barge_ticks;
        let Some(pipeline) = self.pipeline.as_mut() else {
            return (Vec::new(), false);
        };
        if self.state != StreamState::Open {
            return (Vec::new(), barge);
        }
        self.last_voice = Some(now);
        (pipeline.push(stereo), barge)
    }

    /// A silent frame while the tail after the last packet lasts.
    pub fn quiet(&mut self, now: Instant) -> Option<Vec<i16>> {
        let last = self.last_voice?;
        self.loud = 0;
        if now.duration_since(last) > self.tail {
            self.last_voice = None;
            if let Some(pipeline) = self.pipeline.as_mut() {
                pipeline.reset();
            }
            return None;
        }
        Some(vec![0; FRAME_SAMPLES])
    }

    /// Marks the stream refused or lost by the engine. True the first time,
    /// so the caller logs once instead of once per frame.
    pub fn fail(&mut self, now: Instant) -> bool {
        if self.state != StreamState::Open {
            return false;
        }
        self.state = StreamState::Failed {
            retry_at: now + RETRY_AFTER,
        };
        self.last_voice = None;
        if let Some(pipeline) = self.pipeline.as_mut() {
            pipeline.reset();
        }
        true
    }

    /// Whether a listed speaker needs a fresh stream before this packet:
    /// theirs was closed for silence, or the retry wait after a failure ended.
    pub fn wants_stream(&self, now: Instant) -> bool {
        self.allowed
            && match self.state {
                StreamState::Open => false,
                StreamState::Closed => true,
                StreamState::Failed { retry_at } => now >= retry_at,
            }
    }

    /// Switches to a new stream; returns the old one if the engine may still
    /// hold it and it should be closed.
    pub fn restream(&mut self, stream: StreamId) -> Option<StreamId> {
        let old = std::mem::replace(&mut self.stream, stream);
        let closed = self.state == StreamState::Closed;
        self.state = StreamState::Open;
        (!closed).then_some(old)
    }

    /// Closes the stream of a listed speaker silent for [`IDLE_CLOSE`];
    /// true when the caller should tell the engine.
    pub fn idle(&mut self, now: Instant) -> bool {
        if !self.allowed
            || self.state != StreamState::Open
            || self.last_voice.is_some()
            || now.duration_since(self.heard) < IDLE_CLOSE
        {
            return false;
        }
        self.state = StreamState::Closed;
        true
    }

    pub fn armed(&self, now: Instant) -> bool {
        self.armed_until.is_some_and(|until| until > now)
    }
}

/// How long a replaced or closed stream still names its speaker: the
/// engine finishes the turn it was hearing after the stream is closed.
const RETIRED_FOR: Duration = Duration::from_secs(60);

/// Speakers of one room.
#[derive(Default)]
pub(super) struct Speakers {
    pub ssrcs: Ssrcs,
    users: HashMap<u64, Speaker>,
    /// Streams no longer current, with their speaker and when they ended.
    retired: Vec<(StreamId, u64, Instant)>,
}

impl Speakers {
    pub fn get_mut(&mut self, user: u64) -> Option<&mut Speaker> {
        self.users.get_mut(&user)
    }

    pub fn insert(&mut self, user: u64, speaker: Speaker) -> &mut Speaker {
        self.users.entry(user).or_insert(speaker)
    }

    /// The user behind a current stream id.
    pub fn by_stream(&mut self, stream: StreamId) -> Option<(u64, &mut Speaker)> {
        self.users
            .iter_mut()
            .find(|(_, s)| s.stream == stream)
            .map(|(user, s)| (*user, s))
    }

    /// The user a stream belongs or belonged to: a final transcript can
    /// come after its stream was replaced or its speaker left, and must
    /// still be theirs, never someone else's.
    pub fn owner_of(&mut self, stream: StreamId) -> Option<u64> {
        if let Some((user, _)) = self.by_stream(stream) {
            return Some(user);
        }
        let now = Instant::now();
        self.retired
            .retain(|(_, _, at)| now.saturating_duration_since(*at) < RETIRED_FOR);
        self.retired
            .iter()
            .find(|(id, _, _)| *id == stream)
            .map(|(_, user, _)| *user)
    }

    /// Gives `user` a new stream; returns the old one if the engine may still
    /// hold it and it should be closed.
    pub fn restream(&mut self, user: u64, stream: StreamId, now: Instant) -> Option<StreamId> {
        let speaker = self.users.get_mut(&user)?;
        let old = speaker.stream;
        self.retired.push((old, user, now));
        speaker.restream(stream)
    }

    /// Everyone not in `talking`, for the silence tail.
    pub fn others<'a>(
        &'a mut self,
        talking: &'a [u64],
    ) -> impl Iterator<Item = &'a mut Speaker> + 'a {
        self.users
            .iter_mut()
            .filter(move |(user, _)| !talking.contains(user))
            .map(|(_, s)| s)
    }

    /// Removes a user; returns their stream if it was open.
    pub fn remove(&mut self, user: u64) -> Option<StreamId> {
        self.ssrcs.forget(user);
        let speaker = self.users.remove(&user).filter(|s| s.allowed)?;
        self.retired.push((speaker.stream, user, Instant::now()));
        Some(speaker.stream)
    }

    /// Removes everyone; returns the open streams.
    pub fn drain_streams(&mut self) -> Vec<StreamId> {
        self.ssrcs.clear();
        self.retired.clear();
        self.users
            .drain()
            .filter(|(_, s)| s.allowed)
            .map(|(_, s)| s.stream)
            .collect()
    }
}

fn rms(samples: &[i16]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f64 = samples.iter().map(|s| f64::from(*s).powi(2)).sum();
    (sum / samples.len() as f64).sqrt()
}

#[cfg(test)]
#[path = "speakers_tests.rs"]
mod tests;
