//! One layer's audio on the timeline: chunks waiting to be encoded, placed
//! where they were heard, and the file they are encoded into.

use crate::domain::layer::LayerKey;
use crate::domain::pcm::{FRAME, rms, samples};
use crate::infrastructure::track_file::TrackFile;
use std::collections::VecDeque;

/// Loudness above which a frame counts as sound: about -40 dBFS, over
/// Discord's comfort noise.
const SOUND_RMS: f32 = 0.01;

/// Audio placed at `start` on the timeline.
struct Segment {
    start: u64,
    pcm: Vec<f32>,
}

impl Segment {
    fn end(&self) -> u64 {
        self.start + self.pcm.len() as u64
    }
}

/// A layer being written.
pub(crate) struct LayerTrack {
    pub key: LayerKey,
    pub file: TrackFile,
    /// Samples encoded so far; the next frame starts here.
    committed: u64,
    segments: VecDeque<Segment>,
    slack: u64,
    /// Samples of frames with sound.
    pub voiced: u64,
    /// Where the last chunk with sound ended.
    pub last_sound_end: Option<u64>,
}

impl LayerTrack {
    /// A layer whose file starts at the timeline's start.
    pub fn new(key: LayerKey, file: TrackFile) -> Self {
        Self {
            key,
            file,
            committed: 0,
            segments: VecDeque::new(),
            slack: samples(key.kind().slack_ms()),
            voiced: 0,
            last_sound_end: None,
        }
    }

    /// Where placed audio ends: new audio is never put before it.
    pub fn end(&self) -> u64 {
        self.segments.back().map_or(self.committed, Segment::end)
    }

    /// Places audio heard at `at`, right after the layer's end when it
    /// arrived within the layer's slack of it or overlaps it, else at
    /// `at` with silence before it. Returns where it went and whether it
    /// had sound.
    pub fn place(&mut self, at: u64, pcm: Vec<f32>) -> (u64, bool) {
        let end = self.end();
        let start = if at <= end + self.slack { end } else { at };
        let loud_frames = pcm
            .chunks(FRAME)
            .filter(|frame| rms(frame) > SOUND_RMS)
            .count() as u64;
        let loud = loud_frames > 0;
        self.voiced += loud_frames * FRAME as u64;
        let finish = start + pcm.len() as u64;
        if loud {
            self.last_sound_end = Some(finish);
        }
        if pcm.is_empty() {
            return (start, false);
        }
        if let Some(back) = self.segments.back_mut().filter(|b| b.end() == start) {
            back.pcm.extend(pcm);
        } else {
            self.segments.push_back(Segment { start, pcm });
        }
        (start, loud)
    }

    /// Drops audio placed at or after `at`: speech that was cut off.
    pub fn cut(&mut self, at: u64) {
        let at = at.max(self.committed);
        while let Some(back) = self.segments.back_mut() {
            if back.start >= at {
                self.segments.pop_back();
                continue;
            }
            if back.end() > at {
                back.pcm.truncate((at - back.start) as usize);
            }
            break;
        }
    }

    /// The frame at the layer's committed position, silence where nothing
    /// was placed; moves the position on by a frame.
    pub fn next_frame(&mut self, out: &mut [f32; FRAME]) {
        out.fill(0.0);
        let (from, to) = (self.committed, self.committed + FRAME as u64);
        for segment in &self.segments {
            if segment.start >= to {
                break;
            }
            let lo = from.max(segment.start);
            let hi = to.min(segment.end());
            if lo >= hi {
                continue;
            }
            let src = (lo - segment.start) as usize..(hi - segment.start) as usize;
            let dst = (lo - from) as usize..(hi - from) as usize;
            out[dst].copy_from_slice(&segment.pcm[src]);
        }
        while self.segments.front().is_some_and(|s| s.end() <= to) {
            self.segments.pop_front();
        }
        self.committed = to;
    }

    /// Catches a new layer up to `position` with silence.
    pub fn pad_to(&mut self, position: u64) -> std::io::Result<()> {
        let frames = position.saturating_sub(self.committed) / FRAME as u64;
        self.file.write_silence(frames)?;
        self.committed += frames * FRAME as u64;
        Ok(())
    }
}
