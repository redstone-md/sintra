//! Records what one input stream received, as `speech.capture_dir` asks, so
//! `sintra-speech diagnose` can replay live Discord audio stage by stage.

use crate::domain::ports::{Recorder, Recording};
use sintra_speech_protocol::{SAMPLE_RATE, StreamId};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The longest recording kept per stream: two minutes, 3.8 MB of 16-bit
/// PCM, enough for a few test phrases without filling the disk.
pub const CAPTURE_SECONDS: usize = 120;

/// Records every stream into one directory.
pub struct CaptureDir(pub PathBuf);

impl Recorder for CaptureDir {
    fn start(&self, stream: StreamId) -> Option<Box<dyn Recording>> {
        Capture::open(&self.0, stream).map(|c| Box::new(c) as Box<dyn Recording>)
    }
}

/// One stream's recording, written when the stream closes or is full.
struct Capture {
    path: PathBuf,
    pcm: Vec<i16>,
    written: bool,
}

impl Capture {
    /// A recording of `stream` in `dir`.
    fn open(dir: &Path, stream: StreamId) -> Option<Self> {
        if let Err(e) = std::fs::create_dir_all(dir) {
            tracing::warn!(dir = %dir.display(), error = %e, "cannot create the capture directory");
            return None;
        }
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        Some(Self {
            path: dir.join(format!("{seconds}-stream{stream}.wav")),
            pcm: Vec::new(),
            written: false,
        })
    }

    fn write(&mut self) {
        self.written = true;
        let samples: Vec<f32> = self.pcm.iter().map(|s| f32::from(*s) / 32768.0).collect();
        let path = self.path.display().to_string();
        if sherpa_onnx::write(&path, &samples, SAMPLE_RATE as i32) {
            tracing::info!(file = %path, seconds = samples.len() / SAMPLE_RATE as usize, "stream audio captured");
        } else {
            tracing::warn!(file = %path, "cannot write the captured audio");
        }
        self.pcm = Vec::new();
    }
}

impl Recording for Capture {
    /// Adds a frame; past [`CAPTURE_SECONDS`] the file is written and the
    /// rest is ignored.
    fn push(&mut self, frame: &[i16]) {
        if self.written {
            return;
        }
        let room = CAPTURE_SECONDS * SAMPLE_RATE as usize - self.pcm.len();
        self.pcm.extend_from_slice(&frame[..frame.len().min(room)]);
        if self.pcm.len() == CAPTURE_SECONDS * SAMPLE_RATE as usize {
            self.write();
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        if !self.written && !self.pcm.is_empty() {
            self.write();
        }
    }
}
