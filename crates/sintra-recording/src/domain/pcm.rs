//! The sample format every layer is kept in: mono `f32` at 48 kHz, the rate
//! songbird mixes and decodes at, in 20 ms frames, Opus's usual frame.

/// Samples per second of every layer and of the mix.
pub const SAMPLE_RATE: u32 = 48_000;
/// Samples in one 20 ms frame.
pub const FRAME: usize = 960;

/// Samples in `millis` milliseconds.
pub const fn samples(millis: u64) -> u64 {
    millis * SAMPLE_RATE as u64 / 1000
}

/// Milliseconds in `samples` samples.
pub const fn millis(samples: u64) -> u64 {
    samples * 1000 / SAMPLE_RATE as u64
}

/// Discord's decoded voice, interleaved 16-bit stereo, as mono `f32`.
pub fn mono_from_stereo_i16(stereo: &[i16]) -> Vec<f32> {
    stereo
        .chunks_exact(2)
        .map(|pair| (f32::from(pair[0]) + f32::from(pair[1])) / (2.0 * 32_768.0))
        .collect()
}

/// Interleaved `f32` with `channels` channels as mono, scaled by `gain`.
pub fn mono_from_interleaved(samples: &[f32], channels: usize, gain: f32) -> Vec<f32> {
    let channels = channels.max(1);
    samples
        .chunks_exact(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32 * gain)
        .collect()
}

/// 16-bit mono as `f32`.
pub fn from_i16(pcm: &[i16]) -> Vec<f32> {
    pcm.iter().map(|s| f32::from(*s) / 32_768.0).collect()
}

/// Root mean square of `pcm`; 0 for an empty slice.
pub fn rms(pcm: &[f32]) -> f32 {
    if pcm.is_empty() {
        return 0.0;
    }
    (pcm.iter().map(|s| s * s).sum::<f32>() / pcm.len() as f32).sqrt()
}
