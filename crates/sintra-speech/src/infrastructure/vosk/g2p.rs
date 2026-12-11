//! Vosk TTS phonemes for Russian words: the model's dictionary where it
//! departs from the letter rules, and those rules (vosk-tts `g2p.py`,
//! Apache-2.0) for everything else, with `+` marking the stressed vowel.

use std::collections::HashMap;
use std::path::Path;

/// Letters that soften the consonant before them.
const SOFTENING: &str = "яёюиье";
/// After these a «я», «ю», «е» or «ё» starts with [j].
const SYLLABLE_START: &str = "#ъьаяоёуюэеиы-";
const VOWELS: &str = "аеёиоуыэюя";

/// Consonants with a soft pair: the letter, hard and soft phonemes.
fn paired(c: char) -> Option<(&'static str, &'static str)> {
    Some(match c {
        'б' => ("b", "bj"),
        'в' => ("v", "vj"),
        'г' => ("g", "gj"),
        'д' => ("d", "dj"),
        'з' => ("z", "zj"),
        'к' => ("k", "kj"),
        'л' => ("l", "lj"),
        'м' => ("m", "mj"),
        'н' => ("n", "nj"),
        'п' => ("p", "pj"),
        'р' => ("r", "rj"),
        'с' => ("s", "sj"),
        'т' => ("t", "tj"),
        'ф' => ("f", "fj"),
        'х' => ("h", "hj"),
        _ => return None,
    })
}

fn unpaired(c: char) -> Option<&'static str> {
    Some(match c {
        'ж' => "zh",
        'ц' => "c",
        'ч' => "ch",
        'ш' => "sh",
        'щ' => "sch",
        'й' => "j",
        _ => return None,
    })
}

/// A vowel letter's phoneme, unstressed and stressed.
fn vowel(c: char) -> Option<(&'static str, &'static str)> {
    Some(match c {
        'а' | 'я' => ("a0", "a1"),
        'у' | 'ю' => ("u0", "u1"),
        'о' | 'ё' => ("o0", "o1"),
        'э' | 'е' => ("e0", "e1"),
        'и' => ("i0", "i1"),
        'ы' => ("y0", "y1"),
        _ => return None,
    })
}

/// Phonemes of a lower-case word by the letter rules into `out`; `+`
/// before a vowel stresses it. Letters without a phoneme are dropped.
pub fn convert(word: &str, out: &mut Vec<&'static str>) {
    out.clear();
    let mut letters: Vec<(char, bool)> = Vec::with_capacity(word.len() / 2 + 2);
    let mut stressed = false;
    for c in std::iter::once('#').chain(word.chars()).chain(['#']) {
        if c == '+' {
            stressed = true;
        } else {
            letters.push((c, stressed));
            stressed = false;
        }
    }
    let mut previous = None;
    for (i, &(c, stressed)) in letters.iter().enumerate() {
        let next = letters.get(i + 1).map(|l| l.0);
        if previous.is_some_and(|p| SYLLABLE_START.contains(p)) && "яюеё".contains(c) {
            out.push("j");
        }
        // The last letter is the closing `#`, never a consonant.
        if let (Some((hard, soft)), Some(next)) = (paired(c), next) {
            out.push(if SOFTENING.contains(next) { soft } else { hard });
            previous = None;
        } else if let Some(phone) = unpaired(c) {
            out.push(phone);
            previous = Some(c);
        } else {
            if let Some((plain, accented)) = vowel(c) {
                out.push(if stressed { accented } else { plain });
            }
            previous = Some(c);
        }
    }
}

/// A dictionary reading that the rules would get wrong.
struct Reading {
    /// Index of the stressed vowel, if any.
    stress: Option<usize>,
    /// Phoneme ids of the network.
    ids: Box<[u8]>,
    probability: f32,
}

/// The words the rules cannot read, and words of one vowel, whose stress
/// the dictionary knows («на» is unstressed, «дом» stressed).
pub struct Dictionary {
    words: HashMap<Box<str>, Vec<Reading>>,
    /// The network's phoneme ids.
    symbols: HashMap<String, u8>,
}

impl Dictionary {
    /// Reads `dictionary`: `word probability phoneme...` per line.
    /// `symbols` maps phonemes to the network's ids.
    pub fn load(path: &Path, symbols: HashMap<String, u8>) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        // Two million lines: each thread compares its share with the rules.
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
        let mut parts = Vec::with_capacity(threads);
        let mut rest = text.as_str();
        for i in (1..=threads).rev() {
            let cut = rest.len() / i;
            let newline = rest.as_bytes()[cut..].iter().position(|&b| b == b'\n');
            let end = newline.map_or(rest.len(), |n| cut + n + 1);
            parts.push(&rest[..end]);
            rest = &rest[end..];
        }
        let found = std::thread::scope(|scope| {
            let workers: Vec<_> = parts
                .into_iter()
                .map(|part| scope.spawn(|| exceptions(part, &symbols)))
                .collect();
            workers
                .into_iter()
                .map(|w| w.join().unwrap_or_default())
                .collect::<Vec<_>>()
        });
        let mut words: HashMap<Box<str>, Vec<Reading>> = HashMap::new();
        for (word, readings) in found.into_iter().flatten() {
            words.entry(word).or_default().extend(readings);
        }
        words.shrink_to_fit();
        Ok(Self { words, symbols })
    }

    /// The id of a phoneme or punctuation symbol.
    pub fn symbol(&self, phoneme: &str) -> Option<u8> {
        self.symbols.get(phoneme).copied()
    }

    /// Phonemes of a lower-case word, which may carry a `+`: the reading
    /// with that stress if the dictionary has one, else its most likely
    /// reading when no stress is given, else the rules.
    pub fn phonemes(&self, word: &str) -> Vec<u8> {
        let plain: String = word.chars().filter(|&c| c != '+').collect();
        let stress = word
            .find('+')
            .map(|at| word[..at].chars().filter(|c| VOWELS.contains(*c)).count());
        let readings = self.words.get(plain.as_str());
        let chosen = readings.and_then(|all| {
            all.iter()
                .filter(|r| stress.is_none() || r.stress == stress)
                .max_by(|a, b| a.probability.total_cmp(&b.probability))
        });
        if let Some(reading) = chosen {
            return reading.ids.to_vec();
        }
        let mut rules = Vec::new();
        convert(word, &mut rules);
        rules.iter().filter_map(|p| self.symbol(p)).collect()
    }
}

/// The readings in `lines` that the rules get wrong, and those of words
/// with one vowel.
fn exceptions(lines: &str, symbols: &HashMap<String, u8>) -> Vec<(Box<str>, Vec<Reading>)> {
    let mut words: Vec<(Box<str>, Vec<Reading>)> = Vec::new();
    let (mut rules, mut marked, mut phonemes) = (Vec::new(), String::new(), Vec::new());
    for line in lines.lines() {
        let mut fields = line.split_whitespace();
        let (Some(word), Some(probability)) = (fields.next(), fields.next()) else {
            continue;
        };
        phonemes.clear();
        phonemes.extend(fields);
        let stress = phonemes
            .iter()
            .filter(|p| p.ends_with(['0', '1']))
            .position(|p| p.ends_with('1'));
        let single = word.chars().filter(|c| VOWELS.contains(*c)).count() == 1;
        if !single {
            with_stress(word, stress, &mut marked);
            convert(&marked, &mut rules);
            if rules == phonemes {
                continue;
            }
        }
        let reading = Reading {
            stress,
            ids: phonemes
                .iter()
                .filter_map(|p| symbols.get(*p).copied())
                .collect(),
            probability: probability.parse().unwrap_or(0.0),
        };
        // The dictionary lists the readings of a word together.
        match words.last_mut() {
            Some((last, readings)) if **last == *word => readings.push(reading),
            _ => words.push((word.into(), vec![reading])),
        }
    }
    words
}

/// `word` with `+` before its vowel number `stress`, into `out`.
fn with_stress(word: &str, stress: Option<usize>, out: &mut String) {
    out.clear();
    let mut seen = 0;
    for c in word.chars() {
        if VOWELS.contains(c) {
            if Some(seen) == stress {
                out.push('+');
            }
            seen += 1;
        }
        out.push(c);
    }
}

#[cfg(test)]
mod tests {
    use super::convert;

    /// The rules of vosk-tts `g2p.py`, as its docstring shows them.
    #[test]
    fn letters_become_phonemes_with_stress() {
        let rules = |word| {
            let mut out = Vec::new();
            convert(word, &mut out);
            out.join(" ")
        };
        assert_eq!(rules("абстр+акция"), "a0 b s t r a1 k c i0 j a0");
        assert_eq!(rules("з+амок"), "z a1 m o0 k");
        assert_eq!(rules("ёж"), "j o0 zh");
        assert_eq!(rules("пять"), "pj a0 tj");
    }
}
