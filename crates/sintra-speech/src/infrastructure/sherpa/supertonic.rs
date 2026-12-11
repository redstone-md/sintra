//! Supertonic voices through sherpa-onnx: one loaded model, ten speakers.

use crate::domain::catalog::VoiceFiles;
use crate::domain::ports::{ChunkSink, Synthesizer};
use sherpa_onnx::{
    GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsModelConfig,
    OfflineTtsSupertonicModelConfig,
};
use sintra_shared::Locale;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// Flow-matching steps per sentence. Four left Russian speech grainy (UTMOS
/// 2.9-3.2 against 3.9-4.2 at eight); eight cost about 1.8 times as much,
/// RTF 0.25-0.29 on the 4-core test host, near 0.12 on a Ryzen 5 3600X.
const STEPS: i32 = 8;

/// The loaded Supertonic model, shared by every speaker.
pub struct SupertonicModel {
    tts: OfflineTts,
}

impl SupertonicModel {
    /// Loads the model in `dir` with `threads` ONNX threads.
    pub fn load(dir: &Path, threads: usize) -> Result<Arc<Self>, String> {
        let [duration, encoder, estimator, vocoder, json, indexer, voices] =
            VoiceFiles::SUPERTONIC.map(|f| Some(dir.join(f).display().to_string()));
        let config = OfflineTtsConfig {
            model: OfflineTtsModelConfig {
                supertonic: OfflineTtsSupertonicModelConfig {
                    duration_predictor: duration,
                    text_encoder: encoder,
                    vector_estimator: estimator,
                    vocoder,
                    tts_json: json,
                    unicode_indexer: indexer,
                    voice_style: voices,
                },
                num_threads: threads as i32,
                provider: Some("cpu".into()),
                ..Default::default()
            },
            ..Default::default()
        };
        let tts = OfflineTts::create(&config)
            .ok_or_else(|| format!("cannot load Supertonic in {}", dir.display()))?;
        Ok(Arc::new(Self { tts }))
    }
}

/// One speaker of a loaded Supertonic model, speaking one language.
pub struct SupertonicVoice {
    model: Arc<SupertonicModel>,
    speaker: i32,
    language: &'static str,
}

impl SupertonicVoice {
    /// The voice of `speaker` for `locale`.
    pub fn new(model: Arc<SupertonicModel>, speaker: i32, locale: Locale) -> Self {
        let language = match locale {
            Locale::Ru => "ru",
            Locale::En => "en",
        };
        Self {
            model,
            speaker,
            language,
        }
    }
}

impl Synthesizer for SupertonicVoice {
    fn sample_rate(&self) -> u32 {
        u32::try_from(self.model.tts.sample_rate()).unwrap_or(44_100)
    }

    fn speak(&self, text: &str, speed: f32, mut sink: ChunkSink) -> Result<(), String> {
        let generation = GenerationConfig {
            sid: self.speaker,
            speed,
            num_steps: STEPS,
            extra: Some(HashMap::from([(
                "lang".to_string(),
                serde_json::json!(self.language),
            )])),
            ..GenerationConfig::default()
        };
        // Supertonic returns a whole text at once, so sentences are
        // synthesized one by one: the first plays while the next is made.
        for sentence in sentences(text) {
            let audio = self
                .model
                .tts
                .generate_with_config(sentence, &generation, None::<fn(&[f32], f32) -> bool>)
                .ok_or_else(|| "synthesis failed".to_string())?;
            if !sink(audio.samples()) {
                break;
            }
        }
        Ok(())
    }
}

/// Splits after `.`, `!`, `?` or `…` followed by white space.
fn sentences(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let next_is_space = chars.peek().is_some_and(|(_, n)| n.is_whitespace());
        if matches!(c, '.' | '!' | '?' | '…') && next_is_space {
            let end = i + c.len_utf8();
            parts.push(text[start..end].trim());
            start = end;
        }
    }
    parts.push(text[start..].trim());
    parts.retain(|p| !p.is_empty());
    parts
}
