//! Voicing synthesized speech after the engine: its loudness. The engine
//! already spoke at the pace the prosody asked for.

use super::clip::Clip;
use crate::application::audio::to_f32;
use crate::domain::expressive::Prosody;

/// Highest level after a gain: about 1 dB under full scale, leaving room
/// for the overshoot of resampling to 48 kHz.
pub const CEILING: f32 = 0.9;
/// Above this level the limiter starts to bend samples down.
const KNEE: f32 = 0.75;

/// `pcm` at `rate` Hz at the loudness `prosody` asks for.
pub fn shape(pcm: &[i16], rate: u32, prosody: &Prosody) -> Clip {
    if prosody.gain_db == 0.0 {
        return Clip {
            pcm: pcm.to_vec(),
            rate,
        };
    }
    let gain = 10f32.powf(prosody.gain_db / 20.0);
    let samples: Vec<f32> = to_f32(pcm)
        .into_iter()
        .map(|sample| limit(sample * gain))
        .collect();
    Clip::from_f32(&samples, rate)
}

/// A soft limiter: samples below [`KNEE`] pass, louder ones are bent
/// smoothly towards [`CEILING`] instead of clipping.
pub fn limit(sample: f32) -> f32 {
    let level = sample.abs();
    if level <= KNEE {
        return sample;
    }
    let room = CEILING - KNEE;
    let bent = KNEE + room * ((level - KNEE) / room).tanh();
    bent.copysign(sample)
}

#[cfg(test)]
mod tests {
    use super::{CEILING, shape};
    use crate::domain::expressive::{Voicing, Volume};

    /// Loud speech stays under full scale, and voicing never changes the
    /// rate or length of the audio: no pitch shift.
    #[test]
    fn voicing_changes_only_loudness() {
        let pcm: Vec<i16> = (0..22_050)
            .map(|n| ((n as f32 * 0.05).sin() * 30_000.0) as i16)
            .collect();
        for volume in [Volume::Loud, Volume::Whisper] {
            let voicing = Voicing {
                volume,
                ..Voicing::default()
            };
            let clip = shape(&pcm, 22_050, &voicing.prosody());
            assert_eq!((clip.rate, clip.pcm.len()), (22_050, pcm.len()));
            assert!(clip.peak() <= CEILING + 0.001, "{}", clip.peak());
        }
    }
}
