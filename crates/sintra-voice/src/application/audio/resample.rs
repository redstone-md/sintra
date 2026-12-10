//! Whole-buffer resampling of mono audio, for recordings and synthesized
//! speech that arrive at another rate than the one a consumer needs.

use rubato::{FftFixedIn, Resampler};
use sintra_shared::DomainError;

/// Input samples per resampler call; long enough for FFT efficiency.
const CHUNK: usize = 1024;

/// Resamples mono samples in `-1.0..=1.0` from `from` Hz to `to` Hz. The
/// result is trimmed to the expected length, so the resampler's start-up
/// delay does not shift timings by more than a few milliseconds.
pub fn resample(mono: &[f32], from: u32, to: u32) -> Result<Vec<f32>, DomainError> {
    if from == to {
        return Ok(mono.to_vec());
    }
    let mut resampler = FftFixedIn::<f32>::new(from as usize, to as usize, CHUNK, 2, 1)
        .map_err(|e| DomainError::invalid(format!("cannot build the resampler: {e}")))?;
    let expected = (mono.len() as u64 * u64::from(to) / u64::from(from)) as usize;
    let delay = resampler.output_delay();
    let mut out = Vec::with_capacity(expected + delay + CHUNK * 2);
    let mut buffer = resampler.output_buffer_allocate(true);
    // The resampler may round its chunk size for odd rate ratios, so it is
    // asked for each chunk's length; zero padding pushes the last real
    // samples and the start-up delay through until enough output exists.
    let mut input = mono.iter().copied();
    let mut chunk = Vec::new();
    while out.len() < expected + delay {
        chunk.clear();
        let wanted = resampler.input_frames_next();
        chunk.extend(input.by_ref().take(wanted));
        chunk.resize(wanted, 0.0);
        let (_, produced) = resampler
            .process_into_buffer(&[&chunk], &mut buffer, None)
            .map_err(|e| DomainError::invalid(format!("resampling failed: {e}")))?;
        out.extend_from_slice(&buffer[0][..produced]);
    }
    Ok(out.into_iter().skip(delay).take(expected).collect())
}

/// Turns 16-bit PCM into floats in `-1.0..=1.0`.
pub fn to_f32(pcm: &[i16]) -> Vec<f32> {
    pcm.iter().map(|s| f32::from(*s) / 32_768.0).collect()
}

/// Duplicates mono floats into interleaved 16-bit stereo, the layout Discord
/// decodes speakers into.
pub fn to_stereo_i16(mono: &[f32]) -> Vec<i16> {
    mono.iter()
        .flat_map(|s| {
            let v = to_i16(*s);
            [v, v]
        })
        .collect()
}

/// One float sample in `-1.0..=1.0` as 16-bit PCM.
pub fn to_i16(sample: f32) -> i16 {
    (sample * 32_768.0).round().clamp(-32_768.0, 32_767.0) as i16
}

#[cfg(test)]
mod tests {
    use super::resample;

    #[test]
    fn length_and_pitch_survive_resampling() {
        // One second of 440 Hz at 22050 Hz, as a Piper voice produces it.
        let rate = 22_050.0;
        let tone: Vec<f32> = (0..22_050)
            .map(|n| (2.0 * std::f32::consts::PI * 440.0 * n as f32 / rate).sin() * 0.5)
            .collect();
        let out = resample(&tone, 22_050, 48_000).unwrap();
        assert_eq!(out.len(), 48_000);
        let crossings = out[2_000..46_000]
            .windows(2)
            .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
            .count();
        let per_second = crossings as f32 / (44_000.0 / 48_000.0);
        assert!((per_second - 880.0).abs() < 10.0, "{per_second}");
    }
}
