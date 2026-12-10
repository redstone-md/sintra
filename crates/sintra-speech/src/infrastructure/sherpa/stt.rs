//! Streaming zipformer transducers through sherpa-onnx.

use crate::application::permits::Permits;
use crate::domain::catalog::TransducerFiles;
use crate::domain::ports::{Recognition, Recognized, Recognizer};
use crate::infrastructure::sherpa::hotwords::Hotwords;
use sherpa_onnx::{
    OnlineModelConfig, OnlineRecognizer, OnlineRecognizerConfig, OnlineStream,
    OnlineTransducerModelConfig,
};
use sintra_speech_protocol::SAMPLE_RATE;
use std::path::Path;
use std::sync::Arc;

/// Silence appended before the final decode, so the encoder's last chunk is
/// complete and the final words are emitted.
const TAIL_PADDING: usize = SAMPLE_RATE as usize * 3 / 10;

/// Silence fed before the first audio of an utterance. The streaming encoder
/// starts from an empty left context and drops the first word without it
/// ("after early nightfall the yellow lamps" came out as "the yellow lamps").
const LEAD_PADDING: usize = SAMPLE_RATE as usize / 2;

/// One loaded transducer shared by every stream of its language.
pub struct ZipformerRecognizer {
    recognizer: Arc<OnlineRecognizer>,
    permits: Arc<Permits>,
}

impl ZipformerRecognizer {
    /// Loads the model in `dir` with `threads` ONNX threads per decode,
    /// boosting `hotwords` by `boost` per token when given.
    pub fn load(
        dir: &Path,
        files: &TransducerFiles,
        threads: usize,
        hotwords: Option<(&Hotwords, f32)>,
        permits: Arc<Permits>,
    ) -> Result<Self, String> {
        let file = |p: &Path| Some(p.display().to_string());
        let path = |f: &str| Some(dir.join(f).display().to_string());
        let config = OnlineRecognizerConfig {
            model_config: OnlineModelConfig {
                transducer: OnlineTransducerModelConfig {
                    encoder: path(files.encoder),
                    decoder: path(files.decoder),
                    joiner: path(files.joiner),
                },
                tokens: path(files.tokens),
                num_threads: threads as i32,
                modeling_unit: hotwords.map(|(h, _)| h.unit.into()),
                bpe_vocab: hotwords.and_then(|(h, _)| h.vocab.as_deref().and_then(file)),
                ..Default::default()
            },
            // Beam search costs little over greedy on these small models (RTF
            // 0.046 vs 0.055 on one x86 core) and keeps first words more often.
            decoding_method: Some("modified_beam_search".into()),
            max_active_paths: 4,
            // The VAD decides where a turn ends.
            enable_endpoint: false,
            hotwords_file: hotwords.and_then(|(h, _)| file(&h.phrases)),
            hotwords_score: hotwords.map_or(0.0, |(_, boost)| boost),
            ..Default::default()
        };
        let recognizer = OnlineRecognizer::create(&config)
            .ok_or_else(|| format!("cannot load the recognizer in {}", dir.display()))?;
        Ok(Self {
            recognizer: Arc::new(recognizer),
            permits,
        })
    }
}

impl Recognizer for ZipformerRecognizer {
    fn start(&self) -> Box<dyn Recognition> {
        let stream = self.recognizer.create_stream();
        stream.accept_waveform(SAMPLE_RATE as i32, &[0.0; LEAD_PADDING]);
        Box::new(ZipformerRecognition {
            stream,
            recognizer: self.recognizer.clone(),
            permits: self.permits.clone(),
        })
    }
}

struct ZipformerRecognition {
    recognizer: Arc<OnlineRecognizer>,
    stream: OnlineStream,
    permits: Arc<Permits>,
}

impl ZipformerRecognition {
    fn decode_ready(&self) {
        while self.recognizer.is_ready(&self.stream) {
            self.permits.run(|| self.recognizer.decode(&self.stream));
        }
    }

    fn result(&self) -> Recognized {
        let Some(result) = self.recognizer.get_result(&self.stream) else {
            return Recognized::default();
        };
        Recognized {
            // The English model writes upper case and the Russian one lower
            // case; the core matches names and commands on lower case.
            text: result.text.trim().to_lowercase(),
            tokens: result.tokens.len(),
        }
    }
}

impl Recognition for ZipformerRecognition {
    fn accept(&mut self, samples: &[f32]) {
        if !samples.is_empty() {
            self.stream.accept_waveform(SAMPLE_RATE as i32, samples);
        }
    }

    fn partial(&mut self) -> Recognized {
        self.decode_ready();
        self.result()
    }

    fn finish(&mut self) -> Recognized {
        self.stream
            .accept_waveform(SAMPLE_RATE as i32, &[0.0; TAIL_PADDING]);
        self.stream.input_finished();
        self.decode_ready();
        self.result()
    }
}
