//! Loudness of recorded input, for telling a quiet, clipped or noisy
//! microphone apart from a recognition problem.

/// 20 ms at 16 kHz: the frame the core sends.
const FRAME: usize = 320;
/// Samples at or above this magnitude count as clipped.
const CLIP: f32 = 0.999;

/// Levels of one recording, in dBFS unless named otherwise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Levels {
    /// Length in seconds.
    pub seconds: f32,
    /// Highest sample magnitude.
    pub peak_db: f32,
    /// Loudness of speech: the 90th percentile of 20 ms frame RMS.
    pub speech_db: f32,
    /// Background: the 10th percentile of 20 ms frame RMS over frames that
    /// are not digital silence (the core pads pauses with zeros).
    pub noise_db: f32,
    /// Share of samples at full scale.
    pub clipped: f32,
}

impl Levels {
    /// Measures 16 kHz mono samples in `-1.0..=1.0`.
    pub fn measure(samples: &[f32], rate: u32) -> Self {
        let mut frames: Vec<f32> = samples
            .chunks(FRAME)
            .map(|f| (f.iter().map(|s| s * s).sum::<f32>() / f.len() as f32).sqrt())
            .filter(|rms| *rms > 1e-6)
            .collect();
        frames.sort_by(f32::total_cmp);
        let percentile = |p: usize| {
            frames
                .get((frames.len().saturating_sub(1)) * p / 100)
                .copied()
                .unwrap_or(0.0)
        };
        let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        let clipped = samples.iter().filter(|s| s.abs() >= CLIP).count();
        Self {
            seconds: samples.len() as f32 / rate.max(1) as f32,
            peak_db: db(peak),
            speech_db: db(percentile(90)),
            noise_db: db(percentile(10)),
            clipped: clipped as f32 / samples.len().max(1) as f32,
        }
    }

    /// What is wrong with the input, worst first; empty when it looks fine.
    pub fn problems(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.clipped > 0.001 {
            out.push("clipping: lower the microphone gain or turn off its boost");
        }
        if self.speech_db < -45.0 {
            out.push("very quiet speech: raise the microphone volume in Discord");
        } else if self.speech_db < -35.0 {
            out.push("quiet speech: the engine's gain control lifts it, but noise rises with it");
        }
        if self.speech_db - self.noise_db < 15.0 {
            out.push("noisy: less than 15 dB between speech and background");
        }
        out
    }
}

/// Decibels relative to full scale, floored at -100.
pub fn db(amplitude: f32) -> f32 {
    (20.0 * amplitude.max(1e-5).log10()).max(-100.0)
}

#[cfg(test)]
mod tests {
    use super::Levels;

    #[test]
    fn a_quiet_clean_tone_is_reported_quiet_but_not_noisy() {
        // 1 s of silence-padded tone at -46 dBFS RMS over a -80 dBFS hiss.
        let samples: Vec<f32> = (0..32_000)
            .map(|n| {
                let tone = if n >= 16_000 {
                    (n as f32 * 0.3).sin() * 0.0071
                } else {
                    0.0
                };
                tone + if n % 2 == 0 { 1e-4 } else { -1e-4 }
            })
            .collect();
        let levels = Levels::measure(&samples, 16_000);
        assert!((levels.speech_db + 46.0).abs() < 1.0, "{levels:?}");
        assert!(levels.noise_db < -75.0, "{levels:?}");
        assert_eq!(
            levels.problems(),
            vec!["very quiet speech: raise the microphone volume in Discord"]
        );
    }
}
