//! Text cleanup shared by addressing and grammars: transcripts from STT and typed
//! messages differ in case, punctuation and the letter ё.

/// Lowercases, maps ё to е, turns punctuation other than `-` and `'` into spaces
/// and collapses whitespace.
pub fn normalize(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| match c {
            'ё' | 'Ё' => 'е',
            c if c.is_alphanumeric() || c == '-' || c == '\'' => c,
            _ => ' ',
        })
        .collect::<String>()
        .to_lowercase();
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    #[test]
    fn transcripts_and_typed_text_normalize_alike() {
        assert_eq!(
            super::normalize("Синтра, включи ЁЛКУ!"),
            "синтра включи елку"
        );
        assert_eq!(super::normalize("  What's   playing? "), "what's playing");
    }
}
