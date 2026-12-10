//! Who is talking: SSRC to Discord user, and each user's audio stream.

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

/// Speakers of one room.
#[derive(Default)]
pub(super) struct Speakers {
    ssrcs: HashMap<u32, u64>,
    users: HashMap<u64, Speaker>,
}

impl Speakers {
    pub fn map(&mut self, ssrc: u32, user: u64) {
        self.ssrcs.insert(ssrc, user);
    }

    pub fn user_of(&self, ssrc: u32) -> Option<u64> {
        self.ssrcs.get(&ssrc).copied()
    }

    pub fn get_mut(&mut self, user: u64) -> Option<&mut Speaker> {
        self.users.get_mut(&user)
    }

    pub fn insert(&mut self, user: u64, speaker: Speaker) -> &mut Speaker {
        self.users.entry(user).or_insert(speaker)
    }

    /// The user behind a stream id.
    pub fn by_stream(&mut self, stream: StreamId) -> Option<(u64, &mut Speaker)> {
        self.users
            .iter_mut()
            .find(|(_, s)| s.stream == stream)
            .map(|(user, s)| (*user, s))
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
        self.ssrcs.retain(|_, u| *u != user);
        self.users
            .remove(&user)
            .filter(|s| s.allowed)
            .map(|s| s.stream)
    }

    /// Removes everyone; returns the open streams.
    pub fn drain_streams(&mut self) -> Vec<StreamId> {
        self.ssrcs.clear();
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
mod tests {
    use super::{BARGE_TICKS, RETRY_AFTER, Speaker};
    use std::time::{Duration, Instant};

    const TAIL: Duration = Duration::from_millis(1_200);

    #[test]
    fn loud_ticks_trigger_barge_in_once_and_silence_has_a_tail() {
        let now = Instant::now();
        let mut speaker = Speaker::new(1, true, TAIL, now);
        let loud = vec![8_000i16; 1920];
        let fired: Vec<bool> = (0..BARGE_TICKS + 2)
            .map(|_| speaker.hear(&loud, now).1)
            .collect();
        assert_eq!(fired.iter().filter(|f| **f).count(), 1);
        assert_eq!(
            speaker
                .quiet(now + Duration::from_millis(100))
                .unwrap()
                .len(),
            320
        );
        assert!(speaker.quiet(now + Duration::from_secs(2)).is_none());
        assert!(speaker.quiet(now + Duration::from_secs(3)).is_none());
        let mut stranger = Speaker::new(2, false, TAIL, now);
        assert!(stranger.hear(&loud, now).0.is_empty());
    }

    /// The tail must outlast the configured end-of-turn silence, or the
    /// engine never sees the turn end and merges it with the next phrase.
    #[test]
    fn the_tail_outlasts_a_long_end_of_turn() {
        let end_of_turn = Duration::from_millis(2_000);
        let now = Instant::now();
        let mut speaker = Speaker::new(1, true, end_of_turn + super::TAIL_MARGIN, now);
        speaker.hear(&[0i16; 1920], now);
        assert!(
            speaker
                .quiet(now + end_of_turn + Duration::from_millis(500))
                .is_some()
        );
        assert!(speaker.quiet(now + Duration::from_secs(4)).is_none());
    }

    #[test]
    fn a_failed_stream_goes_quiet_and_is_retried_once() {
        let now = Instant::now();
        let mut speaker = Speaker::new(1, true, TAIL, now);
        assert!(speaker.fail(now));
        assert!(!speaker.fail(now), "logged once per stream");
        assert!(speaker.hear(&[9_000i16; 1920], now).0.is_empty());
        assert!(speaker.quiet(now).is_none());
        assert!(!speaker.wants_stream(now));
        assert!(speaker.wants_stream(now + RETRY_AFTER));
        assert_eq!(speaker.restream(5), Some(1));
        assert_eq!(speaker.stream, 5);
        assert!(!speaker.wants_stream(now + RETRY_AFTER));
    }
}
