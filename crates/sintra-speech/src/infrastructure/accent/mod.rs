//! RUAccent (MIT, github.com/Den4ikAI/ruaccent) in its tiny mode: ё
//! restoration and word stress from dictionaries, a character model for
//! unknown words and a cross-encoder for homographs. The Python package
//! cannot run inside the engine, so its pipeline is followed here on the
//! same ONNX models; `ruaccent` 1.6.0 scores 44 of 47 tricky words and
//! this port matches it (docs/speech.md).

mod dictionary;
mod nets;

use crate::domain::text::Accentuator;
use dictionary::{Dictionaries, fix_capital, transfer_stress, vowels};
use nets::{AccentNet, HomographNet, WordLabel, YoNet};
use regex::Regex;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

/// Words, with any stress marks a writer put in them, and punctuation runs.
static TOKEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\w+]+|[^\w\s+]+").expect("valid"));
/// A word in capitals, which the models read in lower case.
static CAPS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-ZА-ЯЁ]{2,}$").expect("valid"));
/// Space before punctuation, which the homograph model never saw.
static SPACE_BEFORE_PUNCT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+([,.?!:;…])").expect("valid"));

/// The loaded dictionaries and networks.
pub struct RuAccent {
    words: Dictionaries,
    accent: AccentNet,
    homograph: HomographNet,
    yo: YoNet,
}

/// One token of a sentence, by byte range.
struct Token<'a> {
    text: &'a str,
    start: usize,
    end: usize,
    /// Character offset, which the ё model's labels use.
    char_start: usize,
}

impl RuAccent {
    /// Loads RUAccent from its directory (`dictionary/` and `nn/`).
    pub fn load(dir: &Path) -> Result<Self, String> {
        let nn = dir.join("nn");
        Ok(Self {
            words: Dictionaries::load(&dir.join("dictionary"))?,
            accent: AccentNet::load(&nn.join("nn_accent"))?,
            homograph: HomographNet::load(&nn.join("nn_omograph").join("tiny2"))?,
            yo: YoNet::load(&nn.join("nn_yo_homograph_resolver"))?,
        })
    }

    fn sentence(&self, sentence: &str, stress: bool) -> Result<String, String> {
        let tokens: Vec<Token<'_>> = TOKEN
            .find_iter(sentence)
            .map(|m| Token {
                text: m.as_str(),
                start: m.start(),
                end: m.end(),
                char_start: sentence[..m.start()].chars().count(),
            })
            .collect();
        let mut words: BTreeMap<usize, String> = tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| t.text.chars().all(char::is_alphabetic))
            .map(|(i, t)| (i, t.text.to_owned()))
            .collect();
        if words.is_empty() {
            return Ok(sentence.to_owned());
        }
        self.restore_yo(sentence, &tokens, &mut words)?;
        if stress {
            self.resolve_homographs(sentence, &tokens, &mut words)?;
            self.stress(&mut words)?;
        }
        let mut out = String::with_capacity(sentence.len() + 16);
        let mut at = 0;
        for (i, word) in &words {
            out.push_str(&sentence[at..tokens[*i].start]);
            out.push_str(word);
            at = tokens[*i].end;
        }
        out.push_str(&sentence[at..]);
        Ok(out)
    }

    fn restore_yo(
        &self,
        sentence: &str,
        tokens: &[Token<'_>],
        words: &mut BTreeMap<usize, String>,
    ) -> Result<(), String> {
        let lower = sentence.to_lowercase();
        let same_length = lower.chars().count() == sentence.chars().count();
        let labels = if lower.contains('е') && same_length {
            self.yo.label(&lower)?
        } else {
            Vec::new()
        };
        for (i, word) in words.iter_mut() {
            let token = &tokens[*i];
            let key = token.text.to_lowercase();
            let plain = self
                .words
                .yo_words
                .get(&key)
                .map_or(token.text, String::as_str);
            *word = fix_capital(token.text, plain);
            if let Some(yo) = self.words.yo_homographs.get(&key)
                && covering(&labels, token.char_start).is_some_and(|l| l.yo)
            {
                *word = fix_capital(token.text, yo);
            }
        }
        Ok(())
    }

    fn resolve_homographs(
        &self,
        sentence: &str,
        tokens: &[Token<'_>],
        words: &mut BTreeMap<usize, String>,
    ) -> Result<(), String> {
        // RUAccent marks a free-standing dash so spaces around it survive.
        let dashed = sentence.replace(" - ", " ~ ");
        let context: Vec<String> = tokens
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let text = words
                    .get(&i)
                    .map_or(&dashed[t.start..t.end], String::as_str);
                if CAPS.is_match(text) {
                    text.to_lowercase()
                } else {
                    text.to_owned()
                }
            })
            .collect();
        for (i, word) in words.iter_mut() {
            let Some(variants) = self.words.homographs.get(&word.to_lowercase()) else {
                continue;
            };
            let mut marked = context.clone();
            marked[*i] = format!(" <w>{}</w> ", word.to_lowercase());
            let text = join_for_model(&marked);
            let mut best = (f32::MIN, variants[0].as_str());
            for variant in variants {
                let score = self.homograph.score(&text, variant)?;
                if score > best.0 {
                    best = (score, variant);
                }
            }
            *word = transfer_stress(word, best.1);
        }
        Ok(())
    }

    fn stress(&self, words: &mut BTreeMap<usize, String>) -> Result<(), String> {
        for word in words.values_mut().filter(|w| !w.contains('+')) {
            if let Some(stressed) = self.words.accents.get(&word.to_lowercase()) {
                *word = transfer_stress(word, stressed);
            } else if vowels(word) > 1 {
                *word = self.accent.put_accent(word)?;
            }
        }
        Ok(())
    }
}

impl Accentuator for RuAccent {
    fn accentuate(&self, text: &str, stress: bool) -> String {
        let mut out = String::with_capacity(text.len() + 32);
        let mut at = 0;
        for sentence in sintra_shared::sentences(text) {
            // `sentences` returns slices of `text`; keep what lies between.
            let start = sentence.as_ptr() as usize - text.as_ptr() as usize;
            out.push_str(&text[at..start]);
            match self.sentence(sentence, stress) {
                Ok(done) => out.push_str(&done),
                Err(error) => {
                    tracing::warn!(%error, "stress placement failed; text left as written");
                    out.push_str(sentence);
                }
            }
            at = start + sentence.len();
        }
        out.push_str(&text[at..]);
        out
    }
}

/// The label of the word that covers character `at`.
fn covering(labels: &[WordLabel], at: usize) -> Option<&WordLabel> {
    labels.iter().find(|l| l.start <= at && at < l.end)
}

/// Tokens joined the way the homograph model saw text in training.
fn join_for_model(tokens: &[String]) -> String {
    let mut text = tokens.join(" ");
    for c in "!\"#$%&'()*,./:;<=>?@[\\]^_`{|}-".chars() {
        if c == '-' {
            text = text.replace(" -", "-").replace("- ", "-");
        }
        text = text.replace(&format!(" {c}"), &c.to_string());
    }
    let text = text.replace('~', "-");
    SPACE_BEFORE_PUNCT.replace_all(&text, "$1").into_owned()
}

#[cfg(test)]
mod tests {
    use super::RuAccent;
    use crate::domain::text::Accentuator;
    use std::path::PathBuf;

    /// Needs the installed `ruaccent-tiny`: `SINTRA_MODELS_DIR=... cargo test
    /// -p sintra-speech -- --ignored homographs`.
    #[test]
    #[ignore = "needs the ruaccent-tiny model files"]
    fn homographs_and_yo_follow_the_sentence() {
        let dir = std::env::var_os("SINTRA_MODELS_DIR").map_or_else(
            || {
                PathBuf::from(std::env::var("HOME").unwrap_or_default())
                    .join(".local/share/sintra/models")
            },
            PathBuf::from,
        );
        let accent = RuAccent::load(&dir.join("ruaccent-tiny")).unwrap();
        let read = |text| accent.accentuate(text, true);
        assert_eq!(read("На двери висит замок."), "На двер+и вис+ит зам+ок.");
        assert_eq!(
            read("Король жил в старинном замке."),
            "Кор+оль жил в стар+инном з+амке."
        );
        assert_eq!(read("Мне звонит мама."), "Мне звон+ит м+ама.");
        assert_eq!(read("Все пришли вовремя."), "Все пришл+и в+овремя.");
        assert_eq!(read("Все готово."), "Всё гот+ово.");
        assert_eq!(
            accent.accentuate("Он еще не пришел.", false),
            "Он ещё не пришёл."
        );
    }
}
