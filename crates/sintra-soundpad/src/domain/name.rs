//! Folding names for comparison: case, `ё`, punctuation and script do not
//! matter, so «Бадум-тсс», "badum tss" and "BA DUM TSS" meet.

use deunicode::deunicode;

/// Lowercase words of letters and digits separated by single spaces, `ё`
/// read as `е`: `"Ба-дум ТСС!"` becomes `"ба дум тсс"`.
pub fn fold(text: &str) -> String {
    let mapped: String = text
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'ё' => 'е',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    mapped.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// [`fold`] transliterated to ASCII: `"бадум тсс"` becomes `"badum tss"`.
pub fn latin(text: &str) -> String {
    fold(&deunicode(&fold(text)))
}

/// An identifier safe as a file name: the Latin words joined by hyphens,
/// at most 40 characters; `"sound"` when nothing is left.
pub fn slug(text: &str) -> String {
    let words = latin(text).replace(' ', "-");
    let cut: String = words.chars().take(40).collect();
    let cut = cut.trim_matches('-');
    if cut.is_empty() {
        "sound".to_owned()
    } else {
        cut.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::{fold, latin, slug};

    #[test]
    fn names_fold_across_case_punctuation_and_script() {
        assert_eq!(fold("Ба-дум ТСС!"), "ба дум тсс");
        assert_eq!(fold("Ёжик"), "ежик");
        assert_eq!(latin("бадум-тсс"), "badum tss");
        assert_eq!(slug("Грустный тромбон"), "grustnyi-trombon");
        assert_eq!(slug("!!!"), "sound");
    }
}
