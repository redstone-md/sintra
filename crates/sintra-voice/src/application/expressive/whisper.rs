//! Turning voiced speech into a whisper. Each short frame keeps its vocal
//! tract shape (linear prediction coefficients) and loudness, but the
//! vocal cords' buzz is replaced by noise: that is what a whisper is.

/// Prediction order: about one pole pair per kilohertz of bandwidth.
const ORDER: usize = 18;
/// Frame length; vowels hold their shape this long.
const FRAME_SECONDS: f32 = 0.025;
/// Pre-emphasis: whispers lack the low-frequency tilt voiced speech has.
const EMPHASIS: f32 = 0.95;
/// Whispers are quieter than the voiced frame whose energy they copy.
const LEVEL: f32 = 0.7;

/// `speech` at `rate` Hz, whispered. The output has the same length.
pub fn whisper(speech: &[f32], rate: u32) -> Vec<f32> {
    let frame = ((rate as f32 * FRAME_SECONDS) as usize).max(ORDER * 4) & !1;
    let hop = frame / 2;
    // A periodic Hann window at half overlap sums to one.
    let window: Vec<f32> = (0..frame)
        .map(|n| 0.5 - 0.5 * (std::f32::consts::TAU * n as f32 / frame as f32).cos())
        .collect();
    let emphasized: Vec<f32> = std::iter::once(speech.first().copied().unwrap_or(0.0))
        .chain(speech.windows(2).map(|w| w[1] - EMPHASIS * w[0]))
        .collect();
    let mut rng = fastrand::Rng::with_seed(0x5eed);
    let mut out = vec![0.0; speech.len() + frame];
    let mut start = 0;
    while start < speech.len() {
        let windowed: Vec<f32> = (0..frame)
            .map(|n| emphasized.get(start + n).copied().unwrap_or(0.0) * window[n])
            .collect();
        // Loudness follows the original frame: the emphasized one lacks the
        // low frequencies that carry most of the energy.
        let energy: f32 = (0..frame)
            .map(|n| (speech.get(start + n).copied().unwrap_or(0.0) * window[n]).powi(2))
            .sum();
        if energy > 1e-9 {
            let lpc = predictor(&windowed);
            let mut history = [0.0f32; ORDER];
            let mut noise: Vec<f32> = (0..frame)
                .map(|n| {
                    let excitation = rng.f32() * 2.0 - 1.0;
                    let predicted: f32 = lpc.iter().zip(&history).map(|(a, y)| a * y).sum();
                    let y = excitation + predicted;
                    history.rotate_right(1);
                    history[0] = y;
                    y * window[n]
                })
                .collect();
            let made: f32 = noise.iter().map(|s| s * s).sum();
            let scale = LEVEL * (energy / made.max(1e-12)).sqrt();
            for (n, sample) in noise.iter_mut().enumerate() {
                out[start + n] += *sample * scale;
            }
        }
        start += hop;
    }
    out.truncate(speech.len());
    out
}

/// Linear prediction coefficients of a windowed frame by Levinson-Durbin:
/// `y[n] ≈ Σ a[k] · y[n-1-k]`.
fn predictor(frame: &[f32]) -> [f32; ORDER] {
    let mut r = [0.0f64; ORDER + 1];
    for (lag, value) in r.iter_mut().enumerate() {
        *value = frame
            .iter()
            .zip(&frame[lag..])
            .map(|(a, b)| f64::from(*a) * f64::from(*b))
            .sum();
    }
    // A little white noise keeps the solution stable on pure tones.
    r[0] *= 1.0 + 1e-4;
    let mut a = [0.0f64; ORDER];
    let mut error = r[0];
    for i in 0..ORDER {
        if error <= 0.0 {
            break;
        }
        let mut k = r[i + 1];
        for j in 0..i {
            k -= a[j] * r[i - j];
        }
        k /= error;
        let previous = a;
        a[i] = k;
        for j in 0..i {
            a[j] = previous[j] - k * previous[i - 1 - j];
        }
        error *= 1.0 - k * k;
    }
    a.map(|c| c as f32)
}

#[cfg(test)]
mod tests {
    use super::whisper;

    /// A whisper keeps the loudness contour but loses the pitch.
    #[test]
    fn a_tone_turns_into_noise_of_similar_loudness() {
        let rate = 22_050;
        let tone: Vec<f32> = (0..rate)
            .map(|n| (std::f32::consts::TAU * 200.0 * n as f32 / rate as f32).sin() * 0.5)
            .collect();
        let out = whisper(&tone, rate as u32);
        assert_eq!(out.len(), tone.len());
        let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
        let ratio = rms(&out[2_000..20_000]) / rms(&tone[2_000..20_000]);
        assert!((0.05..1.5).contains(&ratio), "{ratio}");
        assert!(out.iter().all(|s| s.is_finite()));
    }
}
