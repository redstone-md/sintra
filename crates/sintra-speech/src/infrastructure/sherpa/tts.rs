//! Piper (VITS) voices through sherpa-onnx.

use crate::domain::catalog::VoiceFiles;
use crate::domain::ports::{ChunkSink, Synthesizer};
use sherpa_onnx::{
    GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsModelConfig,
    OfflineTtsVitsModelConfig,
};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// One loaded voice.
pub struct PiperVoice {
    tts: OfflineTts,
    sample_rate: u32,
}

impl PiperVoice {
    /// Loads the voice in `dir` with `threads` ONNX threads.
    pub fn load(dir: &Path, files: &VoiceFiles, threads: usize) -> Result<Self, String> {
        let VoiceFiles::Piper {
            model,
            tokens,
            data_dir,
        } = files
        else {
            return Err(format!("{} is not a Piper voice", dir.display()));
        };
        let path = |f: &str| Some(dir.join(f).display().to_string());
        let config = OfflineTtsConfig {
            model: OfflineTtsModelConfig {
                vits: OfflineTtsVitsModelConfig {
                    model: path(model),
                    tokens: path(tokens),
                    data_dir: path(data_dir),
                    ..Default::default()
                },
                num_threads: threads as i32,
                provider: Some("cpu".into()),
                ..Default::default()
            },
            // One sentence per callback: the first sentence plays while the
            // next one is synthesized.
            max_num_sentences: 1,
            ..Default::default()
        };
        let tts = OfflineTts::create(&config)
            .ok_or_else(|| format!("cannot load the voice in {}", dir.display()))?;
        let sample_rate = u32::try_from(tts.sample_rate()).unwrap_or(22_050);
        Ok(Self { tts, sample_rate })
    }
}

impl Synthesizer for PiperVoice {
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn speak(&self, text: &str, speed: f32, sink: ChunkSink) -> Result<(), String> {
        let sink = Arc::new(Mutex::new(sink));
        let streamed = Arc::new(AtomicBool::new(false));
        let (callback_sink, callback_streamed) = (sink.clone(), streamed.clone());
        // sherpa-onnx turns speed into Piper's length_scale (1 / speed).
        let generation = GenerationConfig {
            speed,
            ..GenerationConfig::default()
        };
        // The callback gets each newly generated sentence, not a running total.
        let callback = move |samples: &[f32], _progress: f32| -> bool {
            callback_streamed.store(true, Ordering::SeqCst);
            let mut sink = callback_sink.lock().unwrap_or_else(PoisonError::into_inner);
            (*sink)(samples)
        };
        let audio = self
            .tts
            .generate_with_config(text, &generation, Some(callback))
            .ok_or_else(|| "synthesis failed".to_string())?;
        if !streamed.load(Ordering::SeqCst) {
            // Some models generate in one piece without calling back.
            let mut sink = sink.lock().unwrap_or_else(PoisonError::into_inner);
            (*sink)(audio.samples());
        }
        Ok(())
    }
}
