//! The sound effects of expressive speech: synthesized on the spot, or a
//! user's own WAV file of the same name.

mod recipes;
mod synth;

use super::clip::Clip;
use super::shape::limit;
use crate::domain::expressive::Sound;
use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

pub use recipes::{LEVEL, LOUDNESS};

/// Longest replacement file played; effects are meant to be short.
const MAX_CUSTOM: Duration = Duration::from_secs(4);
/// Peak a replacement file is scaled down to, so it cannot drown speech.
const CUSTOM_PEAK: f32 = 0.5;

/// Where sound effects come from.
#[derive(Debug, Default)]
pub struct SoundBank {
    custom: HashMap<Sound, Clip>,
}

impl SoundBank {
    /// Synthesized sounds only.
    pub fn synthesized() -> Self {
        Self::default()
    }

    /// Synthesized sounds, each replaced by `<dir>/<name>.wav` where such a
    /// file exists (`laugh.wav`, `fanfare.wav`, ...). Unreadable files are
    /// logged and skipped.
    pub fn with_dir(dir: &Path) -> Self {
        let mut custom = HashMap::new();
        for sound in Sound::ALL {
            let path = dir.join(format!("{}.wav", sound.key()));
            if !path.is_file() {
                continue;
            }
            match read_wav(&path) {
                Ok(clip) => {
                    custom.insert(sound, clip);
                }
                Err(error) => {
                    tracing::warn!(path = %path.display(), %error, "skipping a sound file");
                }
            }
        }
        tracing::info!(dir = %dir.display(), replaced = custom.len(), "sound effects");
        Self { custom }
    }

    /// The audio of `sound`.
    pub fn clip(&self, sound: Sound) -> Clip {
        self.custom
            .get(&sound)
            .cloned()
            .unwrap_or_else(|| Clip::from_f32(&recipes::make(sound), Clip::RATE))
    }
}

/// A WAV file as mono, at most [`MAX_CUSTOM`] long and [`CUSTOM_PEAK`] loud.
fn read_wav(path: &Path) -> Result<Clip, hound::Error> {
    let mut reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    let channels = usize::from(spec.channels.max(1));
    let limit_samples =
        (MAX_CUSTOM.as_secs_f64() * f64::from(spec.sample_rate)) as usize * channels;
    let interleaved: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .take(limit_samples)
            .collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let scale = (1_i64 << (spec.bits_per_sample.clamp(1, 32) - 1)) as f32;
            reader
                .samples::<i32>()
                .take(limit_samples)
                .map(|s| s.map(|v| v as f32 / scale))
                .collect::<Result<_, _>>()?
        }
    };
    let mono: Vec<f32> = interleaved
        .chunks(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect();
    let peak = mono.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let scale = if peak > CUSTOM_PEAK {
        CUSTOM_PEAK / peak
    } else {
        1.0
    };
    let samples: Vec<f32> = mono.iter().map(|s| limit(s * scale)).collect();
    Ok(Clip::from_f32(&samples, spec.sample_rate))
}

#[cfg(test)]
mod tests {
    use super::{LEVEL, LOUDNESS, SoundBank};
    use crate::domain::expressive::Sound;
    use std::time::Duration;

    /// Every effect is short, audible and quieter than speech.
    #[test]
    fn sounds_are_short_and_quiet() {
        let bank = SoundBank::synthesized();
        for sound in Sound::ALL {
            let clip = bank.clip(sound);
            let length = clip.duration();
            assert!(length > Duration::from_millis(80), "{sound:?} {length:?}");
            assert!(length < Duration::from_secs(2), "{sound:?} {length:?}");
            let peak = clip.peak();
            assert!(peak > 0.05 && peak <= LEVEL + 0.001, "{sound:?} {peak}");
            let power = clip
                .pcm
                .iter()
                .map(|s| (f32::from(*s) / 32_768.0).powi(2))
                .sum::<f32>();
            let rms = (power / clip.pcm.len() as f32).sqrt();
            assert!(rms <= LOUDNESS * 1.01, "{sound:?} {rms}");
        }
    }

    /// A user's file replaces the synthesized sound and is kept quiet.
    #[test]
    fn a_wav_file_replaces_a_sound() {
        let dir = tempfile::tempdir().unwrap();
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 16_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(dir.path().join("ding.wav"), spec).unwrap();
        for _ in 0..16_000 {
            writer.write_sample(i16::MAX).unwrap();
        }
        writer.finalize().unwrap();
        let clip = SoundBank::with_dir(dir.path()).clip(Sound::Ding);
        assert_eq!((clip.rate, clip.pcm.len()), (16_000, 8_000));
        assert!(clip.peak() <= 0.51, "{}", clip.peak());
    }
}
