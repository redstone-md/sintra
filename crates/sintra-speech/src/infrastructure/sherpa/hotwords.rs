//! Biases a recognizer toward the assistant's name.
//!
//! The small zipformers rarely saw "Синтра" or "Sintra" in training and hear
//! "тинтера" or drop the word, so addressing by name fails. sherpa-onnx
//! boosts hotwords during beam search; it needs the phrases and a BPE
//! vocabulary to split them into model tokens. The models ship only
//! `tokens.txt`, so the vocabulary is derived from it: token ids follow the
//! BPE merge order, which the negated id reproduces as a score.

use sintra_shared::Locale;
use std::path::{Path, PathBuf};

/// Files a recognizer needs for hotword boosting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotwords {
    /// BPE vocabulary, one `piece<TAB>score` per line.
    pub vocab: PathBuf,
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
    // The English model writes upper case, the Russian one lower case.
    let upper = table
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .any(|t| t.chars().any(|c| c.is_ascii_uppercase()));
    let phrases: Vec<String> = names
        .iter()
        .filter(|n| fits(n, locale))
        .map(|n| {
            if upper {
                n.to_uppercase()
            } else {
                n.to_lowercase()
            }
        })
        .collect();
    if phrases.is_empty() {
        return Ok(None);
    }
    let vocab: String = table
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let piece = parts.next()?;
            let id: i64 = parts.next()?.parse().ok()?;
            Some(format!("{piece}\t{}\n", -id))
        })
        .collect();
    std::fs::create_dir_all(cache)?;
    let files = Hotwords {
        vocab: cache.join(format!("{key}.vocab")),
        phrases: cache.join(format!("{key}.hotwords")),
    };
    std::fs::write(&files.vocab, vocab)?;
    std::fs::write(&files.phrases, phrases.join("\n") + "\n")?;
    Ok(Some(files))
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
            std::fs::read_to_string(&en.vocab).unwrap(),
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
    }
}
