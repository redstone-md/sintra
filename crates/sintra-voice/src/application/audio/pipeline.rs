//! One speaker's audio: 48 kHz interleaved stereo from Discord to 16 kHz mono
//! 20 ms frames for the speech engine.

use super::framer::Framer;
use crate::domain::speech::{FRAME_SAMPLES, SAMPLE_RATE};
use rubato::{FftFixedInOut, Resampler};
use sintra_shared::DomainError;

/// Discord's decoded voice: 48 kHz, two interleaved channels.
pub const INPUT_RATE: usize = 48_000;
/// Samples per 20 ms of one input channel.
const INPUT_CHUNK: usize = 960;

/// Downmixes, resamples and frames one speaker's audio. Keeps resampler
/// state between packets, so there are no clicks at packet boundaries.
pub struct SpeakerPipeline {
    resampler: FftFixedInOut<f32>,
    mono: Vec<f32>,
    out: Vec<Vec<f32>>,
    framer: Framer,
}

impl SpeakerPipeline {
    /// A pipeline from 48 kHz stereo to the protocol's 16 kHz mono frames.
    pub fn new() -> Result<Self, DomainError> {
        // FFT resampling suits the fixed 3:1 ratio and is cheaper per sample
        // than sinc interpolation on a Cortex-A72.
        let resampler = FftFixedInOut::new(INPUT_RATE, SAMPLE_RATE as usize, INPUT_CHUNK, 1)
            .map_err(|e| DomainError::invalid(format!("cannot build the resampler: {e}")))?;
        let out = resampler.output_buffer_allocate(true);
        Ok(Self {
            resampler,
            mono: Vec::with_capacity(INPUT_CHUNK * 2),
            out,
            framer: Framer::new(FRAME_SAMPLES),
        })
    }

    /// Adds interleaved stereo samples and returns the frames they complete.
    /// Lost packets arrive as shorter or longer buffers; they are handled
    /// like any other length.
    pub fn push(&mut self, stereo: &[i16]) -> Vec<Vec<i16>> {
        self.mono.extend(downmix(stereo));
        let mut frames = Vec::new();
        loop {
            let needed = self.resampler.input_frames_next();
            if self.mono.len() < needed {
                break;
            }
            let chunk = [&self.mono[..needed]];
            let produced = match self
                .resampler
                .process_into_buffer(&chunk, &mut self.out, None)
            {
                Ok((_, produced)) => produced,
                // Buffer sizes come from the resampler itself, so this is a bug;
                // dropping the chunk keeps the stream alive.
                Err(_) => 0,
            };
            self.mono.drain(..needed);
            let samples: Vec<i16> = self.out[0][..produced].iter().map(|s| to_i16(*s)).collect();
            frames.extend(self.framer.push(&samples));
        }
        frames
    }

    /// Forgets buffered audio, for example when the speaker stops talking.
    pub fn reset(&mut self) {
        self.resampler.reset();
        self.mono.clear();
        self.framer.clear();
    }
}

/// Averages the two channels of interleaved stereo into mono in `-1.0..=1.0`.
pub fn downmix(stereo: &[i16]) -> impl Iterator<Item = f32> + '_ {
    stereo
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[l, r]| (f32::from(*l) + f32::from(*r)) / (2.0 * 32_768.0))
}

fn to_i16(sample: f32) -> i16 {
    (sample * 32_768.0).round().clamp(-32_768.0, 32_767.0) as i16
}

#[cfg(test)]
mod tests {
    use super::{INPUT_RATE, SpeakerPipeline, downmix};

    /// One second of a 1 kHz tone in 48 kHz stereo, the right channel silent.
    fn tone() -> Vec<i16> {
        (0..INPUT_RATE)
            .flat_map(|n| {
                let t = n as f32 / INPUT_RATE as f32;
                let s = (2.0 * std::f32::consts::PI * 1000.0 * t).sin() * 16_000.0;
                [s as i16, 0]
            })
            .collect()
    }

    #[test]
    fn stereo_48k_becomes_16k_mono_frames_with_the_same_pitch() {
        let mut pipeline = SpeakerPipeline::new().unwrap();
        let audio = tone();
        // Packets of 20 ms, as Discord delivers them.
        let frames: Vec<Vec<i16>> = audio.chunks(1920).flat_map(|p| pipeline.push(p)).collect();
        assert_eq!(frames.len(), 50);
        assert!(frames.iter().all(|f| f.len() == 320));
        // Skip the resampler's start-up delay, then count zero crossings:
        // a 1 kHz tone crosses zero 2000 times a second.
        let steady: Vec<i16> = frames[5..].concat();
        let crossings = steady
            .windows(2)
            .filter(|w| (w[0] < 0) != (w[1] < 0))
            .count();
        let per_second = crossings as f32 / (steady.len() as f32 / 16_000.0);
        assert!((per_second - 2000.0).abs() < 40.0, "{per_second}");
        // Half of 16 000, because one channel is silent.
        let peak = steady.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!((7_500..=8_500).contains(&peak), "{peak}");
    }

    #[test]
    fn downmix_averages_the_channels() {
        let mono: Vec<f32> = downmix(&[16_384, 16_384, 32_767, -32_768]).collect();
        assert_eq!(mono.len(), 2);
        assert!((mono[0] - 0.5).abs() < 1e-6);
        assert!(mono[1].abs() < 1e-4);
    }
}
