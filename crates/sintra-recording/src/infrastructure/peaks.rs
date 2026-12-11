//! Waveform summaries: one byte per [`PEAK_MS`] with the loudest sample,
//! appended as the audio is written so the dashboard can draw a layer
//! without decoding it.

use crate::domain::manifest::PEAK_MS;
use crate::domain::pcm::{FRAME, samples};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// Frames one peak covers.
const FRAMES_PER_PEAK: u32 = (samples(PEAK_MS) / FRAME as u64) as u32;

/// Appends peaks to a `.peaks` file.
pub struct PeakWriter {
    out: BufWriter<File>,
    frames: u32,
    loudest: f32,
}

impl PeakWriter {
    /// Creates `path`.
    pub fn create(path: &Path) -> std::io::Result<Self> {
        Ok(Self {
            out: BufWriter::new(File::create(path)?),
            frames: 0,
            loudest: 0.0,
        })
    }

    /// Takes one frame into the current peak.
    pub fn write(&mut self, frame: &[f32; FRAME]) -> std::io::Result<()> {
        let loudest = frame.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        self.loudest = self.loudest.max(loudest);
        self.frames += 1;
        if self.frames >= FRAMES_PER_PEAK {
            self.out.write_all(&[level(self.loudest)])?;
            self.frames = 0;
            self.loudest = 0.0;
        }
        Ok(())
    }

    /// Writes buffered peaks to the file.
    pub fn flush(&mut self) -> std::io::Result<()> {
        self.out.flush()
    }
}

/// A sample magnitude as 0 to 255.
fn level(magnitude: f32) -> u8 {
    (magnitude.clamp(0.0, 1.0) * 255.0).round() as u8
}
