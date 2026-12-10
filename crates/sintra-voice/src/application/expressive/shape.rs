//! Voicing synthesized speech after the engine: loudness, whisper and pitch.
//! The engine only knows speed, so the rest is done to its audio here.

use super::clip::Clip;
use super::whisper::whisper;
use crate::application::audio::to_f32;
use crate::domain::expressive::Prosody;

/// Highest level after a gain: about 1 dB under full scale, leaving room
/// for the overshoot of resampling to 48 kHz.
pub const CEILING: f32 = 0.9;
/// Above this level the limiter starts to bend samples down.
const KNEE: f32 = 0.75;

/// `pcm` at `rate` Hz voiced as `prosody` asks. The pitch shift is a change
/// of the playback rate; the engine already spoke slower to make up for it.
pub fn shape(pcm: &[i16], rate: u32, prosody: &Prosody) -> Clip {
    if prosody.is_neutral() {
        return Clip {
            pcm: pcm.to_vec(),
            rate,
        };
    }
    let mut samples = to_f32(pcm);
    if prosody.whisper {
        samples = whisper(&samples, rate);
    }
    let gain = 10f32.powf(prosody.gain_db / 20.0);
    for sample in &mut samples {
        *sample = limit(*sample * gain);
    }
    Clip::from_f32(&samples, prosody.playback_rate(rate))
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

    /// Loud speech stays under full scale; whispered speech keeps its length.
    #[test]
    fn loud_speech_never_clips() {
        let pcm: Vec<i16> = (0..22_050)
            .map(|n| ((n as f32 * 0.05).sin() * 30_000.0) as i16)
            .collect();
        let loud = Voicing {
            volume: Volume::Loud,
            ..Voicing::default()
        };
        let clip = shape(&pcm, 22_050, &loud.prosody());
        assert!(clip.peak() <= CEILING + 0.001, "{}", clip.peak());
        let whisper = Voicing {
            volume: Volume::Whisper,
            ..Voicing::default()
        };
        assert_eq!(shape(&pcm, 22_050, &whisper.prosody()).pcm.len(), pcm.len());
    }
}
