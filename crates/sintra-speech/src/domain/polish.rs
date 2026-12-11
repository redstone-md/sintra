//! Final touches on each synthesized sentence before it is sent: loudness,
//! a peak limiter and silence trimming.
//!
//! Supertonic pads every sentence with about half a second of silence on
//! each side, so a reply paused for over a second between sentences. Gain
//! normalization pushed a few Supertonic peaks to full scale, where they
//! clipped.

/// Silence kept before the first sound of a sentence, in seconds.
const MAX_LEAD: f32 = 0.08;
/// Silence kept after the last sound of a sentence, in seconds: a natural
/// pause between sentences.
const MAX_TAIL: f32 = 0.25;
/// Magnitude below which a 10 ms window counts as silence (-50 dBFS).
const SILENCE: f32 = 0.003;
/// Where the limiter starts bending peaks (-1 dBFS).
const KNEE: f32 = 0.891;
/// The limiter's ceiling (-0.2 dBFS), so no sample reaches full scale.
const CEILING: f32 = 0.977;

/// Scales `samples` by `gain`, limits the peaks below full scale and trims
/// the silence around the sound to [`MAX_LEAD`] and [`MAX_TAIL`].
pub fn polish(samples: &[f32], gain: f32, rate: u32) -> Vec<f32> {
    let window = (rate as usize / 100).max(1);
    let loud = |w: &[f32]| w.iter().any(|s| s.abs() * gain > SILENCE);
    let windows: Vec<bool> = samples.chunks(window).map(loud).collect();
    let (Some(first), Some(last)) = (
        windows.iter().position(|l| *l),
        windows.iter().rposition(|l| *l),
    ) else {
        // A sentence of silence still marks a pause, capped like a tail.
        let keep = (MAX_TAIL * rate as f32) as usize;
        return vec![0.0; samples.len().min(keep)];
    };
    let lead = (MAX_LEAD * rate as f32) as usize;
    let tail = (MAX_TAIL * rate as f32) as usize;
    let start = (first * window).saturating_sub(lead);
    let end = ((last + 1) * window + tail).min(samples.len());
    samples[start..end]
        .iter()
        .map(|s| limit(s * gain))
        .collect()
}

/// A soft knee: unchanged below [`KNEE`], then bent toward full scale
/// without reaching it.
fn limit(sample: f32) -> f32 {
    let magnitude = sample.abs();
    if magnitude <= KNEE {
        return sample;
    }
    let room = CEILING - KNEE;
    sample.signum() * (KNEE + room * ((magnitude - KNEE) / room).tanh())
}

#[cfg(test)]
mod tests {
    use super::polish;

    #[test]
    fn long_silences_are_trimmed_and_peaks_stay_below_full_scale() {
        let rate = 1000;
        let mut sentence = vec![0.0; 600];
        sentence.extend((0..300).map(|n| if n % 2 == 0 { 0.8 } else { -0.8 }));
        sentence.extend(vec![0.0; 700]);
        let out = polish(&sentence, 1.5, rate);
        // 80 ms before the sound, 300 ms of it, 250 ms after.
        assert_eq!(out.len(), 80 + 300 + 250);
        assert!(out.iter().all(|s| s.abs() < 0.98));
        assert!(out.iter().any(|s| s.abs() > 0.95));
    }
}
