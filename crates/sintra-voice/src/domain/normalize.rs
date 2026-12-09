//! Text cleanup shared by addressing and grammars: transcripts from STT and typed
//! messages differ in case, punctuation and the letter ё.

/// Lowercases, maps ё to е and typographic apostrophes to `'`, and turns other
/// punctuation into spaces. `'` and `%` survive because they carry meaning ("what's",
/// "5%"); `-` survives only inside a word ("хип-хоп"), so a dash between words
/// ("Синтра - стоп") does not become a token.
pub fn normalize(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let inside_word = |i: usize| {
        i > 0
            && chars[i - 1].is_alphanumeric()
            && chars.get(i + 1).is_some_and(|c| c.is_alphanumeric())
    };
    let cleaned: String = chars
        .iter()
        .enumerate()
        .map(|(i, &c)| match c {
            'ё' | 'Ё' => 'е',
            '’' | 'ʼ' => '\'',
            '-' if inside_word(i) => '-',
            c if c.is_alphanumeric() || c == '\'' || c == '%' => c,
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
        assert_eq!(super::normalize("Синтра - стоп"), "синтра стоп");
        assert_eq!(
            super::normalize("Don’t stop, хип-хоп"),
            "don't stop хип-хоп"
        );
        assert_eq!(super::normalize("громкость 5%"), "громкость 5%");
    }
}
