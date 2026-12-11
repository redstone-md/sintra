//! RUAccent's three networks: the character model that stresses one word,
//! the cross-encoder that picks a homograph's reading and the token
//! classifier that decides «все» or «всё».

use crate::infrastructure::onnx::{Net, row, softmax};
use std::collections::HashMap;
use std::path::Path;
use tokenizers::Tokenizer;

/// Longest word the character model takes: 60 positions minus [bos], [eos].
const MAX_WORD: usize = 58;
/// Below this confidence the word is left unstressed.
const THRESHOLD: f32 = 0.55;
/// The label of the primary stress.
const PRIMARY: usize = 1;

/// Stresses one word letter by letter.
pub struct AccentNet {
    net: Net,
    vocab: HashMap<char, i64>,
    unknown: i64,
    bos: i64,
    eos: i64,
}

impl AccentNet {
    /// Loads `nn_accent`.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let path = dir.join("vocab.txt");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut vocab = HashMap::new();
        let mut special = HashMap::new();
        for (id, token) in (0i64..).zip(text.lines()) {
            let mut chars = token.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => {
                    vocab.insert(c, id);
                }
                _ => {
                    special.insert(token.to_owned(), id);
                }
            }
        }
        let id = |name: &str| special.get(name).copied().ok_or(format!("{name} missing"));
        Ok(Self {
            net: Net::load(&dir.join("model.onnx"), 1)?,
            unknown: id("[unk]")?,
            bos: id("[bos]")?,
            eos: id("[eos]")?,
            vocab,
        })
    }

    /// `word` with `+` before its stressed vowel, or as it was when the
    /// model is unsure.
    pub fn put_accent(&self, word: &str) -> Result<String, String> {
        let letters: Vec<char> = word.chars().collect();
        if letters.len() > MAX_WORD {
            return Ok(word.to_owned());
        }
        let mut ids = vec![self.bos];
        ids.extend(
            word.to_lowercase()
                .chars()
                .map(|c| self.vocab.get(&c).copied().unwrap_or(self.unknown)),
        );
        ids.push(self.eos);
        let n = ids.len();
        let output = self.net.run(vec![
            ("input_ids", row(ids)?),
            ("attention_mask", row(vec![1; n])?),
            ("token_type_ids", row(vec![0; n])?),
        ])?;
        let labels = *output.shape.last().unwrap_or(&1);
        let best = output
            .values
            .chunks(labels)
            .skip(1)
            .take(letters.len())
            .map(softmax)
            .enumerate()
            .filter(|(_, p)| argmax(p) == PRIMARY && p[PRIMARY] >= THRESHOLD)
            .max_by(|a, b| a.1[PRIMARY].total_cmp(&b.1[PRIMARY]));
        Ok(match best {
            Some((at, _)) => letters[..at]
                .iter()
                .chain(&['+'])
                .chain(&letters[at..])
                .collect(),
            None => word.to_owned(),
        })
    }
}

/// Scores a sentence with a marked homograph against one stressed variant.
pub struct HomographNet {
    net: Net,
    tokenizer: Tokenizer,
}

impl HomographNet {
    /// Loads one `nn_omograph` model.
    pub fn load(dir: &Path) -> Result<Self, String> {
        Ok(Self {
            net: Net::load(&dir.join("model.onnx"), 1)?,
            tokenizer: tokenizer(dir)?,
        })
    }

    /// The probability that `variant` is how the marked word in `context`
    /// is read.
    pub fn score(&self, context: &str, variant: &str) -> Result<f32, String> {
        let encoding = self
            .tokenizer
            .encode((context, variant), true)
            .map_err(|e| e.to_string())?;
        let ids = encoding.get_ids().iter().map(|&i| i64::from(i)).collect();
        let mask = encoding
            .get_attention_mask()
            .iter()
            .map(|&m| i64::from(m))
            .collect();
        let output = self.net.run(vec![
            ("input_ids", row(ids)?),
            ("attention_mask", row(mask)?),
        ])?;
        Ok(softmax(&output.values).get(1).copied().unwrap_or(0.0))
    }
}

/// Labels every word of a sentence; used to tell «все» from «всё».
pub struct YoNet {
    net: Net,
    tokenizer: Tokenizer,
    yo: usize,
}

/// The label of one word and where it starts, in characters.
pub struct WordLabel {
    /// Character offset of the word in the sentence.
    pub start: usize,
    /// Character offset after its end.
    pub end: usize,
    /// Whether the word is written with ё.
    pub yo: bool,
}

impl YoNet {
    /// Loads `nn_yo_homograph_resolver`.
    pub fn load(dir: &Path) -> Result<Self, String> {
        Ok(Self {
            net: Net::load(&dir.join("model.onnx"), 1)?,
            tokenizer: tokenizer(dir)?,
            // config.json: 0 NO_YO, 1 PUNCT, 2 YO.
            yo: 2,
        })
    }

    /// Labels of the words of a lower-case sentence. Pieces of one word
    /// share the average of their scores, as in RUAccent.
    pub fn label(&self, sentence: &str) -> Result<Vec<WordLabel>, String> {
        let encoding = self
            .tokenizer
            .encode_char_offsets(sentence, true)
            .map_err(|e| e.to_string())?;
        let ids = encoding.get_ids().iter().map(|&i| i64::from(i)).collect();
        let mask = encoding
            .get_attention_mask()
            .iter()
            .map(|&m| i64::from(m))
            .collect();
        let output = self.net.run(vec![
            ("input_ids", row(ids)?),
            ("attention_mask", row(mask)?),
        ])?;
        let labels = *output.shape.last().unwrap_or(&1);
        let mut words: Vec<(usize, usize, Vec<f32>, usize)> = Vec::new();
        let pieces = encoding
            .get_tokens()
            .iter()
            .zip(encoding.get_offsets())
            .zip(encoding.get_special_tokens_mask())
            .zip(output.values.chunks(labels));
        for (((token, &(start, end)), &special), logits) in pieces {
            if special == 1 {
                continue;
            }
            let scores = softmax(logits);
            let piece = token.starts_with("##") && token.chars().count() != end - start;
            match words.last_mut() {
                Some(word) if piece => {
                    word.1 = end;
                    word.2.iter_mut().zip(&scores).for_each(|(a, s)| *a += s);
                    word.3 += 1;
                }
                _ => words.push((start, end, scores, 1)),
            }
        }
        Ok(words
            .into_iter()
            .map(|(start, end, sums, _)| WordLabel {
                start,
                end,
                yo: argmax(&sums) == self.yo,
            })
            .collect())
    }
}

fn tokenizer(dir: &Path) -> Result<Tokenizer, String> {
    let path = dir.join("tokenizer.json");
    Tokenizer::from_file(&path).map_err(|e| format!("{}: {e}", path.display()))
}

fn argmax(values: &[f32]) -> usize {
    values
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or(0, |(i, _)| i)
}
