//! Helpers for the recording tests: synthetic audio and a decoder for the
//! files written.

use crate::domain::pcm::{FRAME, SAMPLE_RATE, samples};
use ogg::PacketReader;
use opus2::{Channels, Decoder};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// A sine of `hz` at amplitude `level`, `millis` long, mono.
pub fn tone(hz: f32, level: f32, millis: u64) -> Vec<f32> {
    (0..samples(millis))
        .map(|n| (n as f32 * hz * std::f32::consts::TAU / SAMPLE_RATE as f32).sin() * level)
        .collect()
}

/// `mono` as Discord's interleaved 16-bit stereo, in 20 ms ticks.
pub fn stereo_ticks(mono: &[f32]) -> Vec<Vec<i16>> {
    mono.chunks(FRAME)
        .map(|tick| {
            tick.iter()
                .flat_map(|s| {
                    let v = (s * 32_767.0) as i16;
                    [v, v]
                })
                .collect()
        })
        .collect()
}

/// Every sample an Ogg Opus file plays, pre-skip dropped.
pub fn decode(path: &Path) -> Vec<f32> {
    let mut reader = PacketReader::new(BufReader::new(File::open(path).expect("file")));
    let mut decoder = Decoder::new(SAMPLE_RATE, Channels::Mono).expect("decoder");
    let mut out = Vec::new();
    let mut pre_skip = 0usize;
    let mut buffer = vec![0f32; FRAME * 6];
    while let Ok(Some(packet)) = reader.read_packet() {
        if packet.data.starts_with(b"OpusHead") {
            pre_skip = usize::from(u16::from_le_bytes([packet.data[10], packet.data[11]]));
            continue;
        }
        if packet.data.starts_with(b"OpusTags") {
            continue;
        }
        let n = decoder
            .decode_float(&packet.data, &mut buffer, false)
            .expect("decodes");
        out.extend_from_slice(&buffer[..n]);
    }
    out.split_off(pre_skip.min(out.len()))
}

/// Root mean square between two times, in milliseconds.
pub fn level(pcm: &[f32], from_ms: u64, to_ms: u64) -> f32 {
    let from = (samples(from_ms) as usize).min(pcm.len());
    let to = (samples(to_ms) as usize).min(pcm.len());
    crate::domain::pcm::rms(&pcm[from..to])
}
