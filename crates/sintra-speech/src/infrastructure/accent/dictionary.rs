//! The RUAccent dictionaries: ё words, stressed forms and homographs, each a
//! gzipped JSON object keyed by the lower-case word.

use flate2::read::GzDecoder;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// The dictionaries of the tiny mode.
pub struct Dictionaries {
    /// Words always written with ё: «еще» → «ещё».
    pub yo_words: HashMap<String, String>,
    /// Words whose ё depends on the sentence: «все» or «всё».
    pub yo_homographs: HashMap<String, String>,
    /// Stressed forms of words the character model gets wrong.
    pub accents: HashMap<String, String>,
    /// Stress variants of homographs: «замок» → «з+амок», «зам+ок».
    pub homographs: HashMap<String, Vec<String>>,
}

impl Dictionaries {
    /// Reads the dictionaries from RUAccent's `dictionary` directory.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let mut accents: HashMap<String, String> = read(&dir.join("accents_nn.json.gz"))?;
        // RUAccent's own additions: a lone «о» is stressed.
        accents.insert("о".into(), "+о".into());
        let mut homographs: HashMap<String, Vec<String>> = read(&dir.join("omographs.json.gz"))?;
        homographs.insert("коса".into(), vec!["к+оса".into(), "кос+а".into()]);
        Ok(Self {
            yo_words: read(&dir.join("yo_words.json.gz"))?,
            yo_homographs: read(&dir.join("yo_homographs.json.gz"))?,
            accents,
            homographs,
        })
    }
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_reader(BufReader::new(GzDecoder::new(file)))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The letter case of `source` on `target` when both have the same length.
pub fn fix_capital(source: &str, target: &str) -> String {
    if source.chars().count() != target.chars().count() {
        return target.to_owned();
    }
    source
        .chars()
        .zip(target.chars())
        .flat_map(|(s, t)| {
            let upper = s.is_uppercase();
            let mut out: Vec<char> = if upper {
                t.to_uppercase().collect()
            } else {
                t.to_lowercase().collect()
            };
            out.truncate(1);
            out
        })
        .collect()
}

/// The `+` marks of `stressed` placed into `word`, keeping its letters and
/// case: «Замок» with «зам+ок» is «Зам+ок».
pub fn transfer_stress(word: &str, stressed: &str) -> String {
    let letters = stressed.chars().filter(|&c| c != '+').count();
    if letters != word.chars().count() {
        return stressed.to_owned();
    }
    let mut source = word.chars();
    stressed
        .chars()
        .map(|c| {
            if c == '+' {
                '+'
            } else {
                source.next().unwrap_or(c)
            }
        })
        .collect()
}

/// Vowels, which carry stress.
pub fn vowels(word: &str) -> usize {
    word.chars()
        .filter(|c| "аеёиоуыэюяАЕЁИОУЫЭЮЯ".contains(*c))
        .count()
}

#[cfg(test)]
mod tests {
    use super::{fix_capital, transfer_stress};

    #[test]
    fn stress_and_case_carry_over_to_the_written_word() {
        assert_eq!(transfer_stress("Замок", "зам+ок"), "Зам+ок");
        assert_eq!(fix_capital("Еще", "ещё"), "Ещё");
    }
}
