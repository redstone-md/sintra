//! Splitting a reply into clauses, so synthesis of the first one starts
//! while the model is still writing the rest.

use sintra_shared::{MarkupScanner, ends_sentence};

/// Clauses shorter than this are joined to the next, so synthesis is not
/// started for a lone "Ok.".
const MIN_CLAUSE: usize = 24;

/// Cuts text that arrives in pieces into clauses at sentence ends and line
/// breaks, dropping Markdown marks. A sentence end counts once the next
/// character is a space, so "3.5" or "v1.2" is not cut, and never inside
/// square brackets, so an expressive tag such as `[пауза 1.5 с]` stays whole.
/// A full stop waits for the next word: after «ул.», «т. е.» or an initial
/// the sentence goes on, and a cut there dropped the voice's pitch mid-phrase.
#[derive(Debug, Default)]
pub struct ClauseSplitter {
    current: String,
    /// The last character ended a sentence; the next one decides.
    at_end: bool,
    /// Inside `[...]`, where nothing is cut.
    in_tag: bool,
    /// A full stop and a space were seen; the next character decides.
    after_stop: bool,
}

impl ClauseSplitter {
    /// Adds text and returns the clauses it completed.
    pub fn push(&mut self, text: &str) -> Vec<String> {
        let mut out = Vec::new();
        for c in text.chars() {
            if matches!(c, '*' | '_' | '`' | '#') {
                continue;
            }
            if self.after_stop && !c.is_whitespace() {
                self.after_stop = false;
                if ends_sentence(&self.current, Some(c)) && self.long_enough() {
                    out.push(self.take());
                }
            }
            if self.at_end && !self.in_tag && c.is_whitespace() {
                if self.current.ends_with('.') {
                    self.after_stop = true;
                } else if self.long_enough() {
                    out.push(self.take());
                }
            }
            match c {
                '[' => self.in_tag = true,
                ']' | '\n' => self.in_tag = false,
                _ => {}
            }
            self.at_end = matches!(c, '.' | '!' | '?' | '…');
            self.current.push(c);
            if c == '\n' && self.long_enough() {
                out.push(self.take());
            }
        }
        out
    }

    /// The text after the last clause, once the reply is complete.
    pub fn finish(&mut self) -> Option<String> {
        let rest = self.take();
        (!rest.is_empty()).then_some(rest)
    }

    fn long_enough(&self) -> bool {
        self.current.trim().chars().count() >= MIN_CLAUSE
    }

    fn take(&mut self) -> String {
        self.at_end = false;
        self.after_stop = false;
        // The LLM chain already holds tool-call markup back; this is the
        // last filter before a speech synthesizer would read tags aloud.
        let clause = MarkupScanner::strip(&self.current).trim().to_owned();
        self.current.clear();
        clause
    }
}

/// Splits a complete reply into clauses.
pub fn clauses(text: &str) -> Vec<String> {
    let mut splitter = ClauseSplitter::default();
    let mut out = splitter.push(text);
    out.extend(splitter.finish());
    out
}

#[cfg(test)]
mod tests {
    use super::{ClauseSplitter, clauses};

    #[test]
    fn replies_split_into_clauses_without_markdown() {
        let parts = clauses("**Привет!** Сегодня в Москве солнечно, плюс 20.5. Хорошего дня!");
        assert_eq!(
            parts,
            [
                "Привет! Сегодня в Москве солнечно, плюс 20.5.",
                "Хорошего дня!"
            ]
        );
        assert!(clauses("  ").is_empty());
        assert_eq!(clauses("Готово.<｜end▁of▁sentence｜>"), ["Готово."]);
        // Abbreviations and initials do not end a clause.
        assert_eq!(
            clauses("Встретимся на ул. Тверской у дома. Это стихи А. С. Пушкина."),
            [
                "Встретимся на ул. Тверской у дома.",
                "Это стихи А. С. Пушкина."
            ]
        );
    }

    /// The first clause goes to synthesis while the model still writes.
    #[test]
    fn the_first_clause_is_ready_before_the_reply_ends() {
        let mut splitter = ClauseSplitter::default();
        assert!(splitter.push("Сейчас посмотрю погоду").is_empty());
        assert_eq!(
            splitter.push(" в Москве. Завтра"),
            ["Сейчас посмотрю погоду в Москве."]
        );
        assert!(splitter.push(" будет дождь").is_empty());
        assert_eq!(splitter.finish().as_deref(), Some("Завтра будет дождь"));
        assert_eq!(splitter.finish(), None);
    }

    /// A tag that arrives in two pieces and holds a full stop is not cut.
    #[test]
    fn tags_are_never_cut() {
        let mut splitter = ClauseSplitter::default();
        let mut parts = splitter.push("Ну что ж, вот и всё на сегодня. [пауза 1. ");
        parts.extend(splitter.push("5 с] Пока!"));
        parts.extend(splitter.finish());
        assert_eq!(
            parts,
            ["Ну что ж, вот и всё на сегодня.", "[пауза 1. 5 с] Пока!"]
        );
    }
}
