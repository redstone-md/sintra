//! Building blocks of the synthesized sounds: a timeline to mix into,
//! tones, noise and filters.

use super::super::clip::Clip;
use biquad::{Biquad, Coefficients, DirectForm1, ToHertz, Type};
use std::f32::consts::TAU;

/// Sample rate the sounds are made at.
pub const RATE: f32 = Clip::RATE as f32;

/// Seconds as a sample count.
pub fn samples(seconds: f32) -> usize {
    (seconds * RATE).round() as usize
}

/// A buffer that sounds are mixed into at given times.
pub struct Timeline(pub Vec<f32>);

impl Timeline {
    /// Silence of `seconds`.
    pub fn new(seconds: f32) -> Self {
        Self(vec![0.0; samples(seconds)])
    }

    /// Mixes `sound` in at `at` seconds, scaled by `gain`; what runs past
    /// the end is cut.
    pub fn mix(&mut self, at: f32, sound: &[f32], gain: f32) {
        let start = samples(at);
        for (slot, value) in self.0.iter_mut().skip(start).zip(sound) {
            *slot += value * gain;
        }
    }
}

/// A rise over `attack` seconds, then an exponential decay with time
/// constant `decay`, at time `t`.
pub fn strike(t: f32, attack: f32, decay: f32) -> f32 {
    (t / attack).min(1.0) * (-(t - attack).max(0.0) / decay).exp()
}

/// A tone of `seconds` with `partials` as (frequency factor, level) pairs,
/// shaped by `envelope(t)`.
pub fn tone(
    frequency: f32,
    seconds: f32,
    partials: &[(f32, f32)],
    envelope: impl Fn(f32) -> f32,
) -> Vec<f32> {
    (0..samples(seconds))
        .map(|n| {
            let t = n as f32 / RATE;
            let wave: f32 = partials
                .iter()
                .filter(|(factor, _)| frequency * factor < RATE / 2.0)
                .map(|(factor, level)| (TAU * frequency * factor * t).sin() * level)
                .sum();
            wave * envelope(t)
        })
        .collect()
}

/// A tone whose frequency follows `pitch(t)`, shaped by `envelope(t)`.
pub fn glide(seconds: f32, pitch: impl Fn(f32) -> f32, envelope: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut phase = 0.0f32;
    (0..samples(seconds))
        .map(|n| {
            let t = n as f32 / RATE;
            phase = (phase + TAU * pitch(t) / RATE) % TAU;
            phase.sin() * envelope(t)
        })
        .collect()
}

/// Seeded white noise, so a sound is the same every time.
pub fn noise(seconds: f32, seed: u64) -> Vec<f32> {
    let mut rng = fastrand::Rng::with_seed(seed);
    (0..samples(seconds))
        .map(|_| rng.f32() * 2.0 - 1.0)
        .collect()
}

/// A second-order filter of `kind` at `frequency` Hz.
pub fn filter(kind: Type<f32>, frequency: f32, q: f32) -> DirectForm1<f32> {
    DirectForm1::<f32>::new(coefficients(kind, frequency, q))
}

fn coefficients(kind: Type<f32>, frequency: f32, q: f32) -> Coefficients<f32> {
    let frequency = frequency.clamp(20.0, RATE * 0.45);
    Coefficients::<f32>::from_params(kind, RATE.hz(), frequency.hz(), q)
        .expect("a frequency below Nyquist and a positive Q are valid")
}

/// `input` through a filter of `kind`.
pub fn filtered(input: &[f32], kind: Type<f32>, frequency: f32, q: f32) -> Vec<f32> {
    let mut stage = filter(kind, frequency, q);
    input.iter().map(|x| stage.run(*x)).collect()
}

/// `input` through a band-pass whose centre follows `centre(t)`.
pub fn swept(input: &[f32], q: f32, centre: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut stage = filter(Type::BandPass, centre(0.0), q);
    input
        .iter()
        .enumerate()
        .map(|(n, x)| {
            // Retuning every 32 samples is smooth enough and cheap.
            if n % 32 == 0 {
                stage.update_coefficients(coefficients(Type::BandPass, centre(n as f32 / RATE), q));
            }
            stage.run(*x)
        })
        .collect()
}

/// Scales `sound` to peak at `peak`, or lower so its RMS stays under
/// `rms`, and fades its ends against clicks. Sustained sounds such as a
/// buzz are held down by the RMS bound, short ones by the peak.
pub fn finish(mut sound: Vec<f32>, peak: f32, rms: f32) -> Vec<f32> {
    let fade = samples(0.004).min(sound.len() / 2);
    let length = sound.len();
    for n in 0..fade {
        let edge = n as f32 / fade as f32;
        sound[n] *= edge;
        sound[length - 1 - n] *= edge;
    }
    let top = sound.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let power = (sound.iter().map(|s| s * s).sum::<f32>() / length.max(1) as f32).sqrt();
    if top > 0.0 {
        let gain = (peak / top).min(rms / power);
        sound.iter_mut().for_each(|s| *s *= gain);
    }
    sound
}
