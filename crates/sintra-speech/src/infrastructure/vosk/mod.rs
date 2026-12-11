//! Vosk TTS voices (Alpha Cephei, Apache-2.0): a multi-speaker VITS network
//! run through ONNX Runtime with its own phonemizer, which reads the
//! front-end's `+` stress marks.

mod g2p;

use crate::domain::ports::{ChunkSink, Synthesizer};
use crate::domain::text::StressMarks;
use crate::infrastructure::onnx::{Net, floats, ints};
use g2p::Dictionary;
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, LazyLock};

/// Words and the punctuation the network has symbols for.
static PIECE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"[,.?!;:() ]|[^,.?!;:() "«»“”]+"#).expect("valid"));

/// `config.json` of a Vosk model.
#[derive(Deserialize)]
struct Config {
    audio: Audio,
    inference: Inference,
    phoneme_id_map: HashMap<String, Vec<u8>>,
}

#[derive(Deserialize)]
struct Audio {
    sample_rate: u32,
}

#[derive(Deserialize)]
struct Inference {
    noise_level: f32,
    duration_noise_level: f32,
}

/// The loaded network and dictionary, shared by every speaker.
pub struct VoskModel {
    net: Net,
    dictionary: Dictionary,
    sample_rate: u32,
    noise: f32,
    duration_noise: f32,
}

impl VoskModel {
    /// Loads the model in `dir` with `threads` ONNX threads.
    pub fn load(dir: &Path, threads: usize) -> Result<Arc<Self>, String> {
        let path = dir.join("config.json");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let config: Config =
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let symbols = config
            .phoneme_id_map
            .into_iter()
            .filter_map(|(phoneme, ids)| Some((phoneme, *ids.first()?)))
            .collect();
        let net = Net::load(&dir.join("model.onnx"), threads)?;
        let dictionary = Dictionary::load(&dir.join("dictionary"), symbols)?;
        Ok(Arc::new(Self {
            net,
            dictionary,
            sample_rate: config.audio.sample_rate,
            noise: config.inference.noise_level,
            duration_noise: config.inference.duration_noise_level,
        }))
    }

    /// Phoneme ids of one sentence between the start and end symbols, with
    /// a blank between every two, as the network was trained.
    fn ids(&self, sentence: &str) -> Vec<i64> {
        let text = sentence
            .to_lowercase()
            .replace(['—', '–'], "-")
            .replace('…', ".");
        let mut symbols: Vec<u8> = self.dictionary.symbol("^").into_iter().collect();
        for piece in PIECE.find_iter(&text).map(|m| m.as_str()) {
            match self.dictionary.symbol(piece) {
                Some(id) if piece.chars().count() == 1 => symbols.push(id),
                _ => symbols.extend(self.dictionary.phonemes(piece)),
            }
        }
        symbols.extend(self.dictionary.symbol("$"));
        let mut ids = Vec::with_capacity(symbols.len() * 2);
        for (i, id) in symbols.into_iter().enumerate() {
            if i > 0 {
                ids.push(0);
            }
            ids.push(i64::from(id));
        }
        ids
    }
}

/// One speaker of a loaded Vosk model.
pub struct VoskVoice {
    model: Arc<VoskModel>,
    speaker: i64,
}

impl VoskVoice {
    /// The voice of `speaker`.
    pub fn new(model: Arc<VoskModel>, speaker: i64) -> Self {
        Self { model, speaker }
    }
}

impl Synthesizer for VoskVoice {
    fn sample_rate(&self) -> u32 {
        self.model.sample_rate
    }

    fn stress(&self) -> StressMarks {
        StressMarks::Plus
    }

    fn speak(&self, text: &str, speed: f32, mut sink: ChunkSink) -> Result<(), String> {
        let model = &self.model;
        for sentence in sintra_shared::sentences(text) {
            let ids = model.ids(sentence);
            let length = i64::try_from(ids.len()).unwrap_or(i64::MAX);
            let scales = vec![model.noise, 1.0 / speed.max(0.1), model.duration_noise];
            let audio = model.net.run(vec![
                ("input", ints(vec![1, ids.len()], ids)?),
                ("input_lengths", ints(vec![1], vec![length])?),
                ("scales", floats(vec![3], scales)?),
                ("sid", ints(vec![1], vec![self.speaker])?),
            ])?;
            if !sink(&audio.values) {
                break;
            }
        }
        Ok(())
    }
}
