//! Who is talking: SSRC to Discord user, and each user's audio stream.

use sintra_voice::SpeakerPipeline;
use sintra_voice::domain::speech::{FRAME_SAMPLES, StreamId};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Silence sent after a speaker's last packet, so the engine's VAD sees the
/// end of the turn: Discord sends nothing while a person is quiet.
const TAIL: Duration = Duration::from_millis(1_200);
/// Ticks of loud audio that count as talking over the assistant: 160 ms.
pub(super) const BARGE_TICKS: u32 = 8;
/// RMS above which a 20 ms packet counts as speech for barge-in.
const LOUD_RMS: f64 = 1_500.0;
/// How long a bare name or wake word keeps the speaker's next phrase addressed.
pub(super) const ARMED_FOR: Duration = Duration::from_secs(8);

/// One person's audio stream.
pub(super) struct Speaker {
    pub stream: StreamId,
    /// Whether `acl.toml` lists them; unknown speakers are never streamed.
    pub allowed: bool,
    pub armed_until: Option<Instant>,
    pipeline: Option<SpeakerPipeline>,
    last_voice: Option<Instant>,
    loud: u32,
}

impl Speaker {
    pub fn new(stream: StreamId, allowed: bool) -> Self {
        Self {
            stream,
            allowed,
            armed_until: None,
            pipeline: allowed.then(SpeakerPipeline::new).and_then(Result::ok),
            last_voice: None,
            loud: 0,
        }
    }

    /// Feeds one packet; returns the frames to send and whether this packet
    /// completed a run of loud ticks long enough to interrupt speech.
    pub fn hear(&mut self, stereo: &[i16], now: Instant) -> (Vec<Vec<i16>>, bool) {
        let Some(pipeline) = self.pipeline.as_mut() else {
            return (Vec::new(), false);
        };
        self.last_voice = Some(now);
        self.loud = if rms(stereo) > LOUD_RMS {
            self.loud + 1
        } else {
            0
        };
        (pipeline.push(stereo), self.loud == BARGE_TICKS)
    }

    /// A silent frame while the tail after the last packet lasts.
    pub fn quiet(&mut self, now: Instant) -> Option<Vec<i16>> {
        let last = self.last_voice?;
        self.loud = 0;
        if now.duration_since(last) > TAIL {
            self.last_voice = None;
            if let Some(pipeline) = self.pipeline.as_mut() {
                pipeline.reset();
            }
            return None;
        }
        Some(vec![0; FRAME_SAMPLES])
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
    use super::{BARGE_TICKS, Speaker};
    use std::time::{Duration, Instant};

    #[test]
    fn loud_ticks_trigger_barge_in_once_and_silence_has_a_tail() {
        let mut speaker = Speaker::new(1, true);
        let now = Instant::now();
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
        let mut stranger = Speaker::new(2, false);
        assert!(stranger.hear(&loud, now).0.is_empty());
    }
}
