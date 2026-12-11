//! A short two-tone chime before an announcement, generated rather than
//! shipped as a file.

use super::Room;
use super::inputs;
use songbird::tracks::Track;
use std::f32::consts::TAU;
use std::time::Duration;

/// Sample rate of the generated tone.
const RATE: u32 = 24_000;
/// Each note's frequency in Hz and length in milliseconds.
const NOTES: [(f32, u32); 2] = [(880.0, 160), (1_318.5, 240)];
/// Peak amplitude, well below full scale so it does not startle.
const LEVEL: f32 = 0.25;

/// The chime as 16-bit mono samples at [`RATE`], each note faded in and out
/// so it does not click.
fn tone() -> Vec<i16> {
    let mut pcm = Vec::new();
    for (frequency, millis) in NOTES {
        let samples = RATE * millis / 1000;
        let fade = (RATE / 100) as f32;
        for n in 0..samples {
            let t = n as f32 / RATE as f32;
            let edge = (n.min(samples - n) as f32 / fade).min(1.0);
            let value = (TAU * frequency * t).sin() * LEVEL * edge;
            pcm.push((value * f32::from(i16::MAX)) as i16);
        }
    }
    pcm
}

/// How long the chime plays.
fn length() -> Duration {
    Duration::from_millis(NOTES.iter().map(|(_, ms)| u64::from(*ms)).sum())
}

impl Room {
    /// Plays the chime over ducked music and returns once it has played, so
    /// the speech after it does not overlap.
    pub(crate) async fn chime(&self) {
        self.duck(true).await;
        let pcm = tone();
        self.record_clip(sintra_recording::LayerKey::Effects, &pcm, RATE);
        let track = Track::new(inputs::speech(&pcm, RATE)).volume(1.0);
        let _handle = self.call.lock().await.play(track);
        tokio::time::sleep(length()).await;
    }
}

#[cfg(test)]
mod tests {
    use super::{RATE, tone};

    #[test]
    fn the_chime_is_short_and_quiet() {
        let pcm = tone();
        assert_eq!(pcm.len() as u32, RATE * 400 / 1000);
        let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak <= i16::MAX as u16 / 4 + 1, "{peak}");
    }
}
