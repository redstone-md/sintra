//! A piece of ready audio: a sound effect, a pause or shaped speech.

use crate::application::audio::to_i16;
use std::time::Duration;

/// Mono 16-bit audio at its own rate; the player resamples it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clip {
    /// Samples.
    pub pcm: Vec<i16>,
    /// Sample rate of `pcm` in Hz.
    pub rate: u32,
}

impl Clip {
    /// Rate of generated clips: plenty for effects, and cheap.
    pub const RATE: u32 = 24_000;

    /// Silence of `length`.
    pub fn silence(length: Duration) -> Self {
        let samples = (length.as_secs_f64() * f64::from(Self::RATE)).round() as usize;
        Self {
            pcm: vec![0; samples],
            rate: Self::RATE,
        }
    }

    /// Floats in `-1.0..=1.0` at `rate` Hz.
    pub fn from_f32(samples: &[f32], rate: u32) -> Self {
        Self {
            pcm: samples.iter().copied().map(to_i16).collect(),
            rate,
        }
    }

    /// How long it plays.
    pub fn duration(&self) -> Duration {
        Duration::from_secs_f64(self.pcm.len() as f64 / f64::from(self.rate.max(1)))
    }

    /// The highest sample as a fraction of full scale.
    pub fn peak(&self) -> f32 {
        let peak = self.pcm.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        f32::from(peak) / 32_768.0
    }
}
