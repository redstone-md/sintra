//! Addressing for typed messages: the same rules as speech, but the reply to
//! the call keeps the writer's case, punctuation, links and line breaks.

use crate::domain::addressing::Addressing;
use crate::domain::normalize::normalize;

/// Punctuation left dangling where the call or a mention was cut out. Chat
/// adapters trim it too, so typed and spoken text are cleaned alike.
pub const JUNCTION: &[char] = &[',', ';', ':', '—', '–', '-'];

impl Addressing {
    /// Returns `text` without the call and the name when it addresses the
    /// assistant by name, or `None` when it does not. Unlike
    /// [`resolve`](Self::resolve) the rest of the text is not normalized,
    /// because a chat message may carry code, links or formatting.
    pub fn strip_typed(&self, text: &str) -> Option<String> {
        let addressed = self.resolve(text);
        if !addressed.by_name {
            return None;
        }
        let words: Vec<(usize, &str)> = word_spans(text);
        // Which original word each normalized token came from.
        let owners: Vec<usize> = words
            .iter()
            .enumerate()
            .flat_map(|(i, (_, word))| {
                std::iter::repeat_n(
                    i,
                    normalize(word).split(' ').filter(|t| !t.is_empty()).count(),
                )
            })
            .collect();
        let all = normalize(text);
        let all: Vec<&str> = all.split(' ').filter(|t| !t.is_empty()).collect();
        let kept: Vec<&str> = addressed
            .text
            .split(' ')
            .filter(|t| !t.is_empty())
            .collect();
        let prefix = all.iter().zip(&kept).take_while(|(a, k)| a == k).count();
        let suffix = all
            .iter()
            .rev()
            .zip(kept.iter().rev())
            .take(kept.len() - prefix)
            .take_while(|(a, k)| a == k)
            .count();
        let removed = prefix..all.len() - suffix;
        if owners.len() != all.len() || removed.is_empty() {
            return Some(addressed.text);
        }
        let (first, last) = (owners[removed.start], owners[removed.end - 1]);
        // A word that is only partly the call, like "Sintra,play", cannot be cut by words.
        let partial = |word: usize, token: usize| owners.get(token) == Some(&word);
        if (removed.start > 0 && partial(first, removed.start - 1)) || partial(last, removed.end) {
            return Some(addressed.text);
        }
        let start = words[first].0;
        let end = words.get(last + 1).map_or(text.len(), |(at, _)| *at);
        let left = text[..start]
            .trim_end()
            .trim_end_matches(JUNCTION)
            .trim_end();
        let right = text[end..]
            .trim_start()
            .trim_start_matches(JUNCTION)
            .trim_start();
        Some(match (left.is_empty(), right.is_empty()) {
            (false, false) => format!("{left} {right}"),
            _ => format!("{left}{right}"),
        })
    }
}

/// Whitespace-separated words with their byte offsets.
fn word_spans(text: &str) -> Vec<(usize, &str)> {
    let mut spans = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (c.is_whitespace(), start) {
            (true, Some(from)) => {
                spans.push((from, &text[from..at]));
                start = None;
            }
            (false, None) => start = Some(at),
            _ => {}
        }
    }
    spans
}

#[cfg(test)]
mod tests {
    use crate::Addressing;

    #[test]
    fn keeps_the_writers_text_around_the_name() {
        let a = Addressing::default();
        assert_eq!(
            a.strip_typed("Эй, Синтра, открой https://example.com/A?b=1")
                .as_deref(),
            Some("открой https://example.com/A?b=1")
        );
        assert_eq!(
            a.strip_typed("What's up, Sintra?").as_deref(),
            Some("What's up")
        );
        assert_eq!(
            a.strip_typed("Включи, Синтра, джаз").as_deref(),
            Some("Включи джаз")
        );
        assert_eq!(
            a.strip_typed("Синтра - стоп\nи всё").as_deref(),
            Some("стоп\nи всё")
        );
        assert_eq!(a.strip_typed("Синтра,стоп").as_deref(), Some("стоп"));
        assert_eq!(a.strip_typed("песня про Синтру"), None);
    }
}
