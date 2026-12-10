//! Sample format conversions.

/// Converts signed 16-bit PCM to the -1..1 floats sherpa-onnx expects.
pub fn to_f32(pcm: &[i16]) -> Vec<f32> {
    pcm.iter().map(|&s| f32::from(s) / 32768.0).collect()
}

/// Converts floats back to 16-bit PCM, clipping out-of-range peaks that VITS
/// voices sometimes produce.
pub fn to_i16(samples: &[f32]) -> Vec<i16> {
    samples
        .iter()
        .map(|&s| (s * 32767.0).clamp(-32768.0, 32767.0) as i16)
        .collect()
}

/// Milliseconds covered by a sample count at a sample rate.
pub fn samples_to_ms(samples: u64, rate: u32) -> u64 {
    samples * 1000 / u64::from(rate.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversion_round_trips_and_clips() {
        let pcm = [0, 1000, -1000, i16::MAX, i16::MIN];
        let back = to_i16(&to_f32(&pcm));
        for (a, b) in pcm.iter().zip(&back) {
            assert!((i32::from(*a) - i32::from(*b)).abs() <= 1);
        }
        assert_eq!(to_i16(&[2.0, -2.0]), vec![32767, -32768]);
        assert_eq!(samples_to_ms(16_000, 16_000), 1000);
    }
}
