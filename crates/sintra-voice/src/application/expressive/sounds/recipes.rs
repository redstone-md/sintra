//! How each sound is made: tones, noise and filters, no recorded samples.

use super::synth::{
    RATE, Timeline, filter, filtered, finish, glide, noise, samples, strike, swept, tone,
};
use crate::domain::expressive::Sound;
use biquad::{Biquad, Type};

/// Peak level of every sound: about 10 dB under full scale.
pub const LEVEL: f32 = 0.3;
/// Highest RMS of a sound, -25 dBFS: synthesized speech averages about
/// -21 dBFS, so effects sit below the voice around them.
pub const LOUDNESS: f32 = 0.056;

/// The sound as floats at [`super::synth::RATE`].
pub fn make(sound: Sound) -> Vec<f32> {
    let raw = match sound {
        Sound::Laugh => laugh(),
        Sound::Sigh => sigh(),
        Sound::Ding => bell(1_568.0, 0.8),
        Sound::Success => success(),
        Sound::Error => error(),
        Sound::Fanfare => fanfare(),
        Sound::Drumroll => drumroll(),
        Sound::Whoosh => whoosh(),
        Sound::Tick => tick(),
        Sound::Pop => pop(),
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

/// Three short notes and a held one on a brass-like tone.
fn fanfare() -> Vec<f32> {
    let brass: Vec<(f32, f32)> = (1..=8).map(|k| (k as f32, 1.0 / k as f32)).collect();
    let note = |frequency: f32, seconds: f32| {
        let vibrato =
            move |t: f32| frequency * (1.0 + 0.004 * (t * 34.0).sin() * (t > 0.15) as u8 as f32);
        let mut out = vec![0.0; samples(seconds)];
        for &(factor, level) in &brass {
            if frequency * factor > 8_000.0 {
                continue;
            }
            let partial = glide(
                seconds,
                |t| vibrato(t) * factor,
                |t| {
                    // Upper partials swell in after the attack, as a brass player's do.
                    let bloom = (t / (0.01 + 0.01 * factor)).min(1.0);
                    bloom * (t / 0.02).min(1.0) * ((seconds - t) / 0.06).clamp(0.0, 1.0)
                },
            );
            out.iter_mut()
                .zip(partial)
                .for_each(|(o, p)| *o += p * level);
        }
        out
    };
    let mut out = Timeline::new(1.15);
    for at in [0.0, 0.15, 0.3] {
        out.mix(at, &note(392.0, 0.13), 0.8);
    }
    out.mix(0.45, &note(523.25, 0.68), 1.0);
    out.mix(0.45, &note(659.25, 0.68), 0.5);
    filtered(&out.0, Type::LowPass, 3_500.0, 0.7)
}

/// Snare strokes that speed up and swell, ending on an accented hit.
fn drumroll() -> Vec<f32> {
    let mut out = Timeline::new(1.5);
    let snare = |seed, decay| {
        let hiss = filtered(&noise(0.25, seed), Type::BandPass, 2_800.0, 0.6);
        hiss.iter()
            .enumerate()
            .map(|(n, x)| x * strike(n as f32 / RATE, 0.001, decay))
            .collect::<Vec<_>>()
    };
    let (mut at, mut seed) = (0.0f32, 1u64);
    while at < 1.0 {
        let swell = 0.35 + 0.65 * at;
        out.mix(at, &snare(seed, 0.025), swell);
        at += 0.07 - 0.035 * at;
        seed += 1;
    }
    out.mix(1.05, &snare(99, 0.12), 1.4);
    let thump = tone(110.0, 0.4, &[(1.0, 1.0)], |t| strike(t, 0.002, 0.12));
    out.mix(1.05, &thump, 1.2);
    out.0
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

/// A breath out: noise shaped by an open vowel, rising then slowly falling.
fn sigh() -> Vec<f32> {
    const LENGTH: f32 = 1.2;
    let breath = noise(LENGTH, 11);
    let low = swept(&breath, 2.0, |t| 700.0 - 200.0 * t / LENGTH);
    let high = swept(&breath, 3.0, |t| 1_150.0 - 150.0 * t / LENGTH);
    let shaped: Vec<f32> = low.iter().zip(&high).map(|(a, b)| a + 0.5 * b).collect();
    filtered(&shaped, Type::LowPass, 3_000.0, 0.7)
        .iter()
        .enumerate()
        .map(|(n, x)| {
            let t = n as f32 / RATE;
            x * ((t / 0.25).min(1.0) * std::f32::consts::FRAC_PI_2).sin()
                * (-(t - 0.25).max(0.0) / 0.35).exp()
        })
        .collect()
}

/// "Ha-ha-ha": a buzzing source through the formants of "a", each
/// syllable opened by breath, lower and quieter than the last.
fn laugh() -> Vec<f32> {
    const SYLLABLE: f32 = 0.12;
    let mut out = Timeline::new(0.9);
    for k in 0..4 {
        let step = k as f32;
        let pitch = 260.0 * (1.0 - 0.05 * step);
        let buzz = glide(SYLLABLE, |t| pitch * (1.0 - 0.6 * t), |_| 1.0);
        // A sawtooth-like source from the sine: its harmonics give the
        // formant filters something to shape.
        let source: Vec<f32> = buzz
            .iter()
            .map(|s| s.signum() * s.abs().powf(0.3))
            .collect();
        let breath = noise(SYLLABLE, 20 + k as u64);
        let syllable: Vec<f32> = source
            .iter()
            .zip(&breath)
            .enumerate()
            .map(|(n, (voice, air))| {
                let t = n as f32 / RATE;
                let h = (-t / 0.03).exp();
                let shape = (t / 0.015).min(1.0) * ((SYLLABLE - t) / 0.04).clamp(0.0, 1.0);
                (voice * (1.0 - h) + air * (0.3 + h)) * shape
            })
            .collect();
        let mut voiced = vec![0.0; syllable.len()];
        for (centre, q, gain) in [(800.0, 5.0, 1.0), (1_250.0, 6.0, 0.6), (2_600.0, 8.0, 0.25)] {
            let mut formant = filter(Type::BandPass, centre, q);
            for (v, x) in voiced.iter_mut().zip(&syllable) {
                *v += formant.run(*x) * gain;
            }
        }
        out.mix(step * 0.19, &voiced, 1.0 - 0.15 * step);
    }
    out.0
}
