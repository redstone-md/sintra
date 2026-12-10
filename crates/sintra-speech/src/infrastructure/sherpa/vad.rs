//! Silero VAD through sherpa-onnx.

use crate::domain::ports::{VoiceDetector, VoiceDetectorFactory};
use sherpa_onnx::{SileroVadModelConfig, VadModelConfig, VoiceActivityDetector};
use sintra_speech_protocol::SAMPLE_RATE;
use std::path::PathBuf;

/// Creates one Silero detector per stream. Each holds its own small ONNX
/// session (about 2 MB) because the model keeps recurrent state.
pub struct SileroFactory {
    model: PathBuf,
    end_of_turn: f32,
}

impl SileroFactory {
    /// A factory for the model file, ending turns after `end_of_turn` seconds of silence.
    pub fn new(model: PathBuf, end_of_turn: f32) -> Self {
        Self { model, end_of_turn }
    }
}

impl VoiceDetectorFactory for SileroFactory {
    fn create(&self) -> Result<Box<dyn VoiceDetector>, String> {
        let config = VadModelConfig {
            silero_vad: SileroVadModelConfig {
                model: Some(self.model.display().to_string()),
                threshold: 0.5,
                min_silence_duration: self.end_of_turn,
                min_speech_duration: 0.25,
                window_size: 512,
                // Long monologues are cut into turns so the transcript does not wait.
                max_speech_duration: 20.0,
            },
            sample_rate: SAMPLE_RATE as i32,
            num_threads: 1,
            provider: Some("cpu".into()),
            ..Default::default()
        };
        VoiceActivityDetector::create(&config, 30.0)
            .map(|vad| Box::new(Silero(vad)) as Box<dyn VoiceDetector>)
            .ok_or_else(|| format!("cannot load the VAD model {}", self.model.display()))
    }
}

struct Silero(VoiceActivityDetector);

impl VoiceDetector for Silero {
    fn accept(&mut self, samples: &[f32]) {
        self.0.accept_waveform(samples);
        // Finished segments are not used (the recognizer was fed live), so
        // drop them to keep memory flat.
        while !self.0.is_empty() {
            self.0.pop();
        }
    }

    fn is_speech(&self) -> bool {
        self.0.detected()
    }
}
