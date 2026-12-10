//! How each sound is made: tones, noise and filters, no recorded samples.

use super::synth::{RATE, Timeline, filtered, finish, glide, noise, samples, strike, swept, tone};
use crate::domain::expressive::Tone;
use biquad::Type;

/// Peak level of every sound: about 10 dB under full scale.
pub const LEVEL: f32 = 0.3;
/// Highest RMS of a sound, -25 dBFS: synthesized speech averages about
/// -21 dBFS, so effects sit below the voice around them.
pub const LOUDNESS: f32 = 0.056;

/// The tone as floats at [`super::synth::RATE`].
pub fn make(tone: Tone) -> Vec<f32> {
    let raw = match tone {
        Tone::Ding => bell(1_568.0, 0.8),
        Tone::Success => success(),
        Tone::Error => error(),
        Tone::Whoosh => whoosh(),
        Tone::Tick => tick(),
        Tone::Pop => pop(),
    };
    finish(raw, LEVEL, LOUDNESS)
}

/// A struck bell: a fundamental and a quickly fading inharmonic overtone.
fn bell(frequency: f32, seconds: f32) -> Vec<f32> {
    let body = tone(frequency, seconds, &[(1.0, 1.0), (2.0, 0.2)], |t| {
        strike(t, 0.003, 0.25)
    });
    let shimmer = tone(frequency, seconds, &[(2.76, 0.4)], |t| {
        strike(t, 0.002, 0.06)
    });
    body.iter().zip(&shimmer).map(|(a, b)| a + b).collect()
}

fn success() -> Vec<f32> {
    let mut out = Timeline::new(0.85);
    for (n, frequency) in [1_046.5, 1_318.5, 1_568.0].into_iter().enumerate() {
        out.mix(n as f32 * 0.09, &bell(frequency, 0.65), 1.0);
    }
    out.0
}

/// Two falling low notes, hollow like a square wave.
fn error() -> Vec<f32> {
    let square = [(1.0, 1.0), (3.0, 0.3), (5.0, 0.15)];
    let note = |frequency| {
        tone(frequency, 0.2, &square, |t| {
            (t / 0.01).min(1.0) * ((0.2 - t) / 0.03).clamp(0.0, 1.0)
        })
    };
    let mut out = Timeline::new(0.46);
    out.mix(0.0, &note(311.0), 1.0);
    out.mix(0.24, &note(233.0), 1.0);
    filtered(&out.0, Type::LowPass, 1_800.0, 0.7)
}

/// Noise through a band-pass that sweeps up, swelling and fading.
fn whoosh() -> Vec<f32> {
    const LENGTH: f32 = 0.6;
    let air = swept(&noise(LENGTH, 7), 1.4, |t| 300.0 * 10f32.powf(t / LENGTH));
    air.iter()
        .enumerate()
        .map(|(n, x)| {
            x * (std::f32::consts::PI * n as f32 / samples(LENGTH) as f32)
                .sin()
                .powi(2)
        })
        .collect()
}

/// A clock's tick and tock.
fn tick() -> Vec<f32> {
    let click = |frequency, seed| {
        let ring = tone(frequency, 0.05, &[(1.0, 1.0)], |t| strike(t, 0.0005, 0.006));
        let snap = filtered(&noise(0.05, seed), Type::HighPass, 3_000.0, 0.7);
        ring.iter()
            .zip(snap)
            .enumerate()
            .map(|(n, (r, s))| r + s * strike(n as f32 / RATE, 0.0002, 0.002) * 0.6)
            .collect::<Vec<_>>()
    };
    let mut out = Timeline::new(0.4);
    out.mix(0.0, &click(2_200.0, 3), 1.0);
    out.mix(0.3, &click(1_700.0, 4), 0.9);
    out.0
}

/// A short downward glide, like a bubble or a cork.
fn pop() -> Vec<f32> {
    glide(
        0.12,
        |t| 1_000.0 * 4f32.powf(-t / 0.06),
        |t| strike(t, 0.001, 0.025),
    )
}
