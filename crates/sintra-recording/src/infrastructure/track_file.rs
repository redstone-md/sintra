//! One audio file of a recording with its waveform: a layer or the mix.

use crate::domain::manifest::FileEntry;
use crate::domain::pcm::FRAME;
use crate::infrastructure::ogg_opus::OggOpusWriter;
use crate::infrastructure::peaks::PeakWriter;
use std::path::{Path, PathBuf};

/// Writes `<name>.opus` and `<name>.peaks` under a recording's folder.
pub struct TrackFile {
    opus: OggOpusWriter,
    peaks: PeakWriter,
    entry: FileEntry,
    path: PathBuf,
}

impl TrackFile {
    /// Creates the files of `name` (a path relative to `dir` without an
    /// extension) with an Opus stream of `bitrate` bits per second.
    pub fn create(dir: &Path, name: &str, bitrate: i32, serial: u32) -> std::io::Result<Self> {
        let entry = FileEntry {
            file: format!("{name}.opus"),
            peaks: format!("{name}.peaks"),
            bytes: 0,
        };
        let path = dir.join(&entry.file);
        Ok(Self {
            opus: OggOpusWriter::create(&path, bitrate, serial)?,
            peaks: PeakWriter::create(&dir.join(&entry.peaks))?,
            entry,
            path,
        })
    }

    /// Writes one frame.
    pub fn write(&mut self, frame: &[f32; FRAME]) -> std::io::Result<()> {
        self.opus.write(frame)?;
        self.peaks.write(frame)
    }

    /// Writes `frames` frames of silence.
    pub fn write_silence(&mut self, frames: u64) -> std::io::Result<()> {
        for _ in 0..frames {
            self.write(&[0.0; FRAME])?;
        }
        Ok(())
    }

    /// Flushes the waveform; the audio flushes itself page by page.
    pub fn flush(&mut self) -> std::io::Result<()> {
        self.peaks.flush()
    }

    /// The entry with the file's current size.
    pub fn entry(&self) -> FileEntry {
        FileEntry {
            bytes: file_size(&self.path),
            ..self.entry.clone()
        }
    }

    /// Ends the stream; returns the final entry.
    pub fn finish(mut self) -> std::io::Result<FileEntry> {
        self.peaks.flush()?;
        self.opus.finish()?;
        Ok(FileEntry {
            bytes: file_size(&self.path),
            ..self.entry
        })
    }
}

/// Size of a file, 0 when it is missing.
pub fn file_size(path: &Path) -> u64 {
    std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}
