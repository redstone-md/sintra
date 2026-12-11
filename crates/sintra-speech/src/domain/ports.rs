//! Ports for the native engines, so the stream logic can be tested without
//! models and the sherpa-onnx adapters stay in `infrastructure`.

use crate::domain::text::StressMarks;

/// Voice activity detection on one stream.
pub trait VoiceDetector: Send {
    /// Feeds 16 kHz samples.
    fn accept(&mut self, samples: &[f32]);
    /// True while the detector is inside a speech segment. It turns false only
    /// after the configured end-of-turn silence.
    fn is_speech(&self) -> bool;
}

/// Creates a detector per stream; detectors keep per-stream state.
pub trait VoiceDetectorFactory: Send + Sync {
    /// A fresh detector.
    fn create(&self) -> Result<Box<dyn VoiceDetector>, String>;
}

/// The text of a recognition so far.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recognized {
    /// Lower-case text.
    pub text: String,
    /// Number of tokens behind the text.
    pub tokens: usize,
}

/// A loaded streaming recognizer for one language, shared by all streams.
pub trait Recognizer: Send + Sync {
    /// Starts recognizing one utterance.
    fn start(&self) -> Box<dyn Recognition>;
}

/// One utterance being recognized.
pub trait Recognition: Send {
    /// Feeds 16 kHz samples.
    fn accept(&mut self, samples: &[f32]);
    /// Decodes what is ready and returns the text so far.
    fn partial(&mut self) -> Recognized;
    /// Flushes the model and returns the final text.
    fn finish(&mut self) -> Recognized;
}

/// A loaded offline recognizer for one language: the second pass that
/// decodes a whole finished utterance again.
pub trait Transcriber: Send + Sync {
    /// Decodes 16 kHz samples of one utterance.
    fn transcribe(&self, samples: &[f32]) -> Result<Recognized, String>;
}

/// Receives synthesized audio as it is produced; returns false to stop.
pub type ChunkSink = Box<dyn FnMut(&[f32]) -> bool + Send + 'static>;

/// A loaded voice.
pub trait Synthesizer: Send + Sync {
    /// Sample rate of the produced audio.
    fn sample_rate(&self) -> u32;
    /// Speaks `text` at `speed` times the normal rate, passing audio to
    /// `sink` sentence by sentence.
    fn speak(&self, text: &str, speed: f32, sink: ChunkSink) -> Result<(), String>;
    /// How the voice takes word stress in its text.
    fn stress(&self) -> StressMarks {
        StressMarks::None
    }
}

/// Keeps a copy of the audio each stream receives (`speech.capture_dir`).
pub trait Recorder: Send + Sync {
    /// Starts recording a newly opened stream; none when it cannot.
    fn start(&self, stream: u64) -> Option<Box<dyn Recording>>;
}

/// One stream's recording; it is saved when dropped.
pub trait Recording: Send {
    /// Adds one 16 kHz frame.
    fn push(&mut self, frame: &[i16]);
}
