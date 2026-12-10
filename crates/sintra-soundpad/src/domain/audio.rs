//! Decoded sound and the two things done to it before it plays: matching
//! its loudness to speech and capping its length.

use std::time::Duration;

/// Sample rate of decoded sounds: Discord's, so the player does not resample.
pub const RATE: u32 = 48_000;
/// Loudness sounds are brought to, in dBFS over their audible part.
/// Synthesized speech averages about -21 dBFS, so a sound sits a little
/// under the voice instead of blasting over it.
pub const TARGET_DB: f32 = -24.0;
/// Highest peak after the gain, about 3 dB under full scale.
pub const CEILING: f32 = 0.7;
/// Most a quiet recording is raised: beyond this only its noise grows.
const MAX_BOOST_DB: f32 = 18.0;
/// Fade at a cut, so the cap does not click.
const FADE: Duration = Duration::from_millis(80);
/// Loudness is measured in blocks this long.
const BLOCK: Duration = Duration::from_millis(100);
/// Blocks quieter than this are silence and do not count.
const ABSOLUTE_GATE_DB: f32 = -70.0;
/// Blocks this far under the average of the audible ones do not count
/// either: a long quiet tail must not make a short bang louder.
const RELATIVE_GATE_DB: f32 = 10.0;

/// Mono samples in `-1.0..=1.0` at [`RATE`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pcm {
    /// The samples.
    pub samples: Vec<f32>,
}

impl Pcm {
    /// Samples at [`RATE`].
    pub fn new(samples: Vec<f32>) -> Self {
        Self { samples }
    }

    /// How long it plays.
    pub fn duration(&self) -> Duration {
        Duration::from_secs_f64(self.samples.len() as f64 / f64::from(RATE))
    }

    /// The highest sample as a fraction of full scale.
    pub fn peak(&self) -> f32 {
        self.samples.iter().fold(0.0, |m, s| m.max(s.abs()))
    }

    /// Loudness in dBFS, measured like EBU R128 without its frequency
    /// weighting: the mean power of 100 ms blocks that pass an absolute
    /// and a relative gate. `None` for silence.
    pub fn loudness_db(&self) -> Option<f32> {
        let block = samples_in(BLOCK).max(1);
        let powers: Vec<f32> = self
            .samples
            .chunks(block)
            .map(|chunk| chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32)
            .filter(|power| db(*power) > ABSOLUTE_GATE_DB)
            .collect();
        if powers.is_empty() {
            return None;
        }
        let gate = db(mean(&powers)) - RELATIVE_GATE_DB;
        let loud: Vec<f32> = powers.into_iter().filter(|p| db(*p) > gate).collect();
        Some(db(mean(&loud)))
    }

    /// The sound at [`TARGET_DB`], peaks under [`CEILING`], at most `cap`
    /// long with a short fade where it is cut.
    pub fn normalized(&self, cap: Duration) -> Self {
        let mut samples = self.samples.clone();
        let limit = samples_in(cap);
        if samples.len() > limit {
            samples.truncate(limit);
            let fade = samples_in(FADE).min(limit);
            let start = limit - fade;
            for (n, sample) in samples[start..].iter_mut().enumerate() {
                *sample *= 1.0 - (n + 1) as f32 / fade as f32;
            }
        }
        let Some(loudness) = self.loudness_db() else {
            return Self::new(samples);
        };
        let wanted = 10f32.powf((TARGET_DB - loudness).min(MAX_BOOST_DB) / 20.0);
        let peak = Self::new(samples.clone()).peak().max(1e-6);
        let gain = wanted.min(CEILING / peak);
        Self::new(samples.into_iter().map(|s| s * gain).collect())
    }
}

fn samples_in(length: Duration) -> usize {
    (length.as_secs_f64() * f64::from(RATE)).round() as usize
}

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len().max(1) as f32
}

fn db(power: f32) -> f32 {
    10.0 * power.max(1e-12).log10()
}

#[cfg(test)]
mod tests {
    use super::{CEILING, Pcm, RATE, TARGET_DB};
    use std::time::Duration;

    fn tone(seconds: f32, level: f32) -> Pcm {
        let n = (seconds * RATE as f32) as usize;
        Pcm::new((0..n).map(|i| (i as f32 * 0.05).sin() * level).collect())
    }

    /// A blaring clip and a whisper-quiet one end up equally loud, under
    /// the ceiling, and a long one is cut to the cap.
    #[test]
    fn sounds_are_matched_in_loudness_and_capped() {
        let cap = Duration::from_secs(10);
        for level in [0.99, 0.03] {
            let out = tone(1.0, level).normalized(cap);
            let loudness = out.loudness_db().unwrap();
            assert!((loudness - TARGET_DB).abs() < 0.5, "{level}: {loudness}");
            assert!(out.peak() <= CEILING + 1e-4);
        }
        let long = tone(30.0, 0.5).normalized(cap);
        assert_eq!(long.duration(), cap);
        assert!(long.samples.last().unwrap().abs() < 1e-3, "faded out");
        assert_eq!(Pcm::new(vec![0.0; 4800]).loudness_db(), None);
    }
}
