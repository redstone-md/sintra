//! Automatic gain control for one input stream.
//!
//! Discord delivers people at very different levels: a quiet microphone
//! without Discord's own gain control arrives near -45 dBFS, where Silero
//! misses whole phrases and the recognizers drop first words. The control
//! only lifts quiet input, by at most [`MAX_GAIN_DB`], and never lifts the
//! background above [`NOISE_CEILING_DB`], so silence stays silence.

use crate::domain::levels::db;

/// Level the loudest frames of recent speech are brought to.
const TARGET_DB: f32 = -22.0;
/// Most the control lifts a stream.
const MAX_GAIN_DB: f32 = 24.0;
/// The background is not lifted above this.
const NOISE_CEILING_DB: f32 = -50.0;
/// Speech envelope release per 20 ms frame: 6 dB in 20 s. A fast release
/// lifted a talker in the background (a TV, a neighbour's voice through the
/// microphone) within seconds of the speaker falling silent, and the
/// recognizer transcribed them.
const SPEECH_RELEASE_DB: f32 = 0.006;
/// Background estimate rise per 20 ms frame: 3 dB a second.
const NOISE_RISE_DB: f32 = 0.06;
/// Gain change per frame: rising slowly avoids pumping on a breath, falling
/// fast avoids clipping a shout.
const GAIN_UP_DB: f32 = 0.5;
const GAIN_DOWN_DB: f32 = 3.0;
/// Frames quieter than this are digital silence (the core's padding) and
/// tell nothing about the speaker.
const SILENCE_DB: f32 = -90.0;

/// The gain state of one stream.
#[derive(Debug, Clone)]
pub struct GainControl {
    speech_db: f32,
    noise_db: f32,
    gain_db: f32,
}

impl Default for GainControl {
    fn default() -> Self {
        Self {
            // Both estimates start from the first frame heard: the speech
            // envelope rises to it at once and the background falls to it.
            speech_db: SILENCE_DB,
            noise_db: 0.0,
            gain_db: 0.0,
        }
    }
}

impl GainControl {
    /// Scales one frame in place and returns the gain applied, in dB.
    pub fn apply(&mut self, frame: &mut [f32]) -> f32 {
        let rms = (frame.iter().map(|s| s * s).sum::<f32>() / frame.len().max(1) as f32).sqrt();
        let level = db(rms);
        if level > SILENCE_DB {
            self.speech_db = level.max(self.speech_db - SPEECH_RELEASE_DB);
            self.noise_db = level.min(self.noise_db + NOISE_RISE_DB);
        }
        let wanted = (TARGET_DB - self.speech_db)
            .min(NOISE_CEILING_DB - self.noise_db)
            .clamp(0.0, MAX_GAIN_DB);
        self.gain_db = if wanted > self.gain_db {
            (self.gain_db + GAIN_UP_DB).min(wanted)
        } else {
            (self.gain_db - GAIN_DOWN_DB).max(wanted)
        };
        if self.gain_db > 0.0 {
            let factor = 10f32.powf(self.gain_db / 20.0);
            for s in frame.iter_mut() {
                *s = (*s * factor).clamp(-1.0, 1.0);
            }
        }
        self.gain_db
    }
}

#[cfg(test)]
mod tests {
    use super::GainControl;
    use crate::domain::levels::db;

    fn frame(amplitude: f32, n: usize) -> Vec<f32> {
        (0..320)
            .map(|i| ((i + n) as f32 * 0.2).sin() * amplitude)
            .collect()
    }

    fn rms_db(f: &[f32]) -> f32 {
        db((f.iter().map(|s| s * s).sum::<f32>() / f.len() as f32).sqrt())
    }

    #[test]
    fn quiet_speech_is_lifted_and_loud_speech_is_left_alone() {
        let mut quiet = GainControl::default();
        let mut last = Vec::new();
        // Two seconds of speech at -45 dBFS over a -75 dBFS background.
        for n in 0..100 {
            let mut f = frame(if n % 5 == 0 { 0.00025 } else { 0.0079 }, n);
            quiet.apply(&mut f);
            last = f;
        }
        assert!(rms_db(&last) > -30.0, "{}", rms_db(&last));
        let mut loud = GainControl::default();
        let mut f = frame(0.1, 0);
        assert_eq!(loud.apply(&mut f), 0.0);
    }

    #[test]
    fn the_background_is_not_lifted_into_speech() {
        let mut agc = GainControl::default();
        let mut f = Vec::new();
        // Ten seconds of a -60 dBFS hum alone.
        for n in 0..500 {
            f = frame(0.0014, n);
            agc.apply(&mut f);
        }
        assert!(rms_db(&f) <= -49.0, "{}", rms_db(&f));
    }

    #[test]
    fn a_background_talker_after_the_speaker_stops_is_not_lifted() {
        let mut agc = GainControl::default();
        // Two seconds of speech at -20 dBFS with pauses at -70, then five
        // seconds of a talker at -38.
        for n in 0..100 {
            agc.apply(&mut frame(if n % 5 == 0 { 0.00045 } else { 0.14 }, n));
        }
        let mut gain = 0.0;
        for n in 0..250 {
            gain = agc.apply(&mut frame(0.018, n));
        }
        assert!(gain < 3.0, "{gain}");
    }
}
