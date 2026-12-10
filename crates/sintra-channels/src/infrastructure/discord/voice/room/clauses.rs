//! Splitting a reply into clauses, so synthesis of the first one starts
//! while the rest is still queued.

/// Clauses shorter than this are joined to the next, so synthesis is not
/// started for a lone "Ok.".
const MIN_CLAUSE: usize = 24;

/// Splits a reply into clauses at sentence ends and line breaks.
pub(super) fn clauses(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        if matches!(c, '*' | '_' | '`' | '#') {
            continue;
        }
        current.push(c);
        if matches!(c, '.' | '!' | '?' | '…' | '\n') && current.trim().chars().count() >= MIN_CLAUSE
        {
            out.push(current.trim().to_owned());
            current.clear();
        }
    }
    if !current.trim().is_empty() {
        out.push(current.trim().to_owned());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::clauses;

    #[test]
    fn replies_split_into_clauses_without_markdown() {
        let parts = clauses("**Привет!** Сегодня в Москве солнечно, плюс двадцать. Хорошего дня!");
        assert_eq!(
            parts,
            [
                "Привет! Сегодня в Москве солнечно, плюс двадцать.",
                "Хорошего дня!"
            ]
        );
        assert!(clauses("  ").is_empty());
    }
}
