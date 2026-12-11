//! The second pass: offline NeMo or zipformer transducers through sherpa-onnx.

use crate::application::permits::Permits;
use crate::domain::catalog::OfflineFiles;
use crate::domain::ports::{Recognized, Transcriber};
use crate::infrastructure::sherpa::hotwords::Hotwords;
use sherpa_onnx::{
    OfflineModelConfig, OfflineRecognizer, OfflineRecognizerConfig, OfflineTransducerModelConfig,
};
use sintra_speech_protocol::SAMPLE_RATE;
use std::path::Path;
use std::sync::Arc;

/// Silence around the utterance. Parakeet TDT returns nothing (or "Yeah.")
/// for some utterances that start right at the first word, which is how a
/// fresh Discord stream starts; a little silence on both sides avoids it.
const LEAD_PADDING: usize = SAMPLE_RATE as usize * 3 / 10;
const TAIL_PADDING: usize = SAMPLE_RATE as usize / 2;

/// One loaded offline transducer shared by every stream of its language.
pub struct OfflineTranscriber {
    recognizer: OfflineRecognizer,
    permits: Arc<Permits>,
}

impl OfflineTranscriber {
    /// Loads the model in `dir` with `threads` ONNX threads per decode,
    /// boosting `hotwords` by `boost` per token when given.
    pub fn load(
        dir: &Path,
        files: &OfflineFiles,
        threads: usize,
        hotwords: Option<(&Hotwords, f32)>,
        permits: Arc<Permits>,
    ) -> Result<Self, String> {
        let file = |p: &Path| Some(p.display().to_string());
        let path = |f: &str| Some(dir.join(f).display().to_string());
        let t = &files.transducer;
        let config = OfflineRecognizerConfig {
            model_config: OfflineModelConfig {
                transducer: OfflineTransducerModelConfig {
                    encoder: path(t.encoder),
                    decoder: path(t.decoder),
                    joiner: path(t.joiner),
                },
                tokens: path(t.tokens),
                num_threads: threads as i32,
                model_type: Some(
                    if files.nemo {
                        "nemo_transducer"
                    } else {
                        "transducer"
                    }
                    .into(),
                ),
                modeling_unit: hotwords.map(|(h, _)| h.unit.into()),
                bpe_vocab: hotwords.and_then(|(h, _)| h.vocab.as_deref().and_then(file)),
                ..Default::default()
            },
            // Hotwords need beam search; it costs about 5% over greedy here.
            decoding_method: Some("modified_beam_search".into()),
            max_active_paths: 4,
            hotwords_file: hotwords.and_then(|(h, _)| file(&h.phrases)),
            hotwords_score: hotwords.map_or(0.0, |(_, boost)| boost),
            ..Default::default()
        };
        let recognizer = OfflineRecognizer::create(&config)
            .ok_or_else(|| format!("cannot load the second-pass model in {}", dir.display()))?;
        Ok(Self {
            recognizer,
            permits,
        })
    }
}

impl Transcriber for OfflineTranscriber {
    fn transcribe(&self, samples: &[f32]) -> Result<Recognized, String> {
        let stream = self.recognizer.create_stream();
        let mut padded = vec![0.0; LEAD_PADDING];
        padded.extend_from_slice(samples);
        padded.resize(padded.len() + TAIL_PADDING, 0.0);
        stream.accept_waveform(SAMPLE_RATE as i32, &padded);
        self.permits.run(|| self.recognizer.decode(&stream));
        let result = stream
            .get_result()
            .ok_or_else(|| "the second pass returned no result".to_string())?;
        Ok(Recognized {
            text: plain(&result.text),
            tokens: result.tokens.len(),
        })
    }
}

/// The streaming models' style: lower case, no punctuation. Parakeet writes
/// "Sintra, play some jazz."; the core matches names and commands on plain
/// words. Apostrophes and hyphens inside words, digits and `%` stay.
fn plain(text: &str) -> String {
    let lowered = text.to_lowercase();
    let mut out = String::with_capacity(lowered.len());
    let chars: Vec<char> = lowered.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let inside = i > 0
            && chars[i - 1].is_alphanumeric()
            && chars.get(i + 1).is_some_and(|n| n.is_alphanumeric());
        let keep = c.is_alphanumeric() || c == '%' || ((c == '\'' || c == '-') && inside);
        out.push(if keep { c } else { ' ' });
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    #[test]
    fn punctuation_and_case_are_dropped_as_the_streaming_models_do() {
        assert_eq!(
            super::plain("Okay Sintra, what's the weather? 30% - fine."),
            "okay sintra what's the weather 30% fine"
        );
        assert_eq!(super::plain("Что-нибудь ещё?"), "что-нибудь ещё");
    }
}
