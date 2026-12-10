//! Biases a recognizer toward the assistant's name.
//!
//! The small zipformers rarely saw "Синтра" or "Sintra" in training and hear
//! "тинтера" or drop the word, so addressing by name fails. sherpa-onnx
//! boosts hotwords during beam search; it needs the phrases split into model
//! tokens. Character vocabularies (GigaAM) split them letter by letter. BPE
//! models ship only `tokens.txt`, so their vocabulary is derived from it:
//! token ids follow the BPE merge order, which the negated id reproduces as
//! a score.

use sintra_shared::Locale;
use std::path::{Path, PathBuf};

/// Files a recognizer needs for hotword boosting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotwords {
    /// sherpa-onnx modeling unit: `bpe` or `cjkchar` (any single characters).
    pub unit: &'static str,
    /// BPE vocabulary, one `piece<TAB>score` per line; `None` for characters.
    pub vocab: Option<PathBuf>,
    /// Phrases, one per line.
    pub phrases: PathBuf,
}

/// Writes the vocabulary and phrase files for the names this recognizer can
/// spell into `cache`, or returns `None` when none of the names fits its
/// script. `tokens` is the model's `tokens.txt`; `key` names the files.
pub fn prepare(
    tokens: &Path,
    names: &[String],
    locale: Locale,
    cache: &Path,
    key: &str,
) -> std::io::Result<Option<Hotwords>> {
    let table = std::fs::read_to_string(tokens)?;
    let pieces: Vec<&str> = table
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter(|t| !t.starts_with('<'))
        .collect();
    let upper = pieces.iter().any(|t| t.chars().any(char::is_uppercase));
    let lower = pieces.iter().any(|t| t.chars().any(char::is_lowercase));
    let phrases: Vec<String> = names
        .iter()
        .filter(|n| fits(n, locale))
        .flat_map(|n| spellings(n, upper, lower))
        .collect();
    if phrases.is_empty() {
        return Ok(None);
    }
    std::fs::create_dir_all(cache)?;
    let bpe = pieces.iter().any(|t| t.contains('▁'));
    let vocab = if bpe {
        let text: String = table
            .lines()
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                let piece = parts.next()?;
                let id: i64 = parts.next()?.parse().ok()?;
                Some(format!("{piece}\t{}\n", -id))
            })
            .collect();
        let path = cache.join(format!("{key}.vocab"));
        std::fs::write(&path, text)?;
        Some(path)
    } else {
        None
    };
    let files = Hotwords {
        unit: if bpe { "bpe" } else { "cjkchar" },
        vocab,
        phrases: cache.join(format!("{key}.hotwords")),
    };
    std::fs::write(&files.phrases, phrases.join("\n") + "\n")?;
    Ok(Some(files))
}

/// How a name is written for a vocabulary: upper case for an upper-case
/// model, lower case for a lower-case one, and both the capitalized and the
/// lower-case form for a cased model (Parakeet writes "Sintra, play").
fn spellings(name: &str, upper: bool, lower: bool) -> Vec<String> {
    let lowered = name.to_lowercase();
    match (upper, lower) {
        (true, false) => vec![name.to_uppercase()],
        (true, true) => {
            let mut chars = lowered.chars();
            let first: String = chars
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .collect();
            vec![format!("{first}{}", chars.as_str()), lowered]
        }
        _ => vec![lowered],
    }
}

/// Whether a name is written in the recognizer's script.
fn fits(name: &str, locale: Locale) -> bool {
    let cyrillic = name.chars().any(is_cyrillic);
    name.chars().any(char::is_alphabetic) && cyrillic == (locale == Locale::Ru)
}

fn is_cyrillic(c: char) -> bool {
    ('\u{0400}'..='\u{04FF}').contains(&c)
}

#[cfg(test)]
mod tests {
    use super::prepare;
    use sintra_shared::Locale;

    #[test]
    fn each_recognizer_gets_the_names_in_its_script_and_case() {
        let dir = tempfile::tempdir().unwrap();
        let tokens = dir.path().join("tokens.txt");
        std::fs::write(&tokens, "<blk> 0\n▁S 1\nIN 2\n").unwrap();
        let names = ["синтра".to_string(), "Sintra".to_string()];
        let en = prepare(&tokens, &names, Locale::En, dir.path(), "en")
            .unwrap()
            .unwrap();
        assert_eq!(std::fs::read_to_string(&en.phrases).unwrap(), "SINTRA\n");
        assert_eq!(
            std::fs::read_to_string(en.vocab.unwrap()).unwrap(),
            "<blk>\t0\n▁S\t-1\nIN\t-2\n"
        );
        let ru = prepare(&tokens, &names[..1], Locale::Ru, dir.path(), "ru").unwrap();
        // Upper-case tokens: the name is upper-cased for this model too.
        assert_eq!(
            std::fs::read_to_string(ru.unwrap().phrases).unwrap(),
            "СИНТРА\n"
        );
        assert!(
            prepare(&tokens, &names[..1], Locale::En, dir.path(), "x")
                .unwrap()
                .is_none()
        );
        // A cased character vocabulary gets both spellings and no BPE.
        std::fs::write(&tokens, "<blk> 0\nС 1\nи 2\n").unwrap();
        let cased = prepare(&tokens, &names[..1], Locale::Ru, dir.path(), "c")
            .unwrap()
            .unwrap();
        assert_eq!((cased.unit, cased.vocab), ("cjkchar", None));
        assert_eq!(
            std::fs::read_to_string(cased.phrases).unwrap(),
            "Синтра\nсинтра\n"
        );
    }
}
