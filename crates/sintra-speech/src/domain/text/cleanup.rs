//! Text a voice must not read as written: Markdown, emoji and links.
//!
//! espeak-ng names emoji («смайлик с улыбкой»), spells URLs letter by letter
//! and reads list markers; Supertonic skips them silently but loses the pause
//! a list item ended with.

use regex::Regex;
use sintra_shared::Locale;
use std::sync::LazyLock;

/// `[text](url)`: the text is read, the address dropped.
static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\]]+)\]\([^)\s]+\)").expect("valid"));
/// A bare address, read as its host name.
static URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:https?://|www\.)(?:www\.)?([\w-]+(?:\.[\w-]+)+)(?:/[^\s)]*[^\s).,!?;:])?/?")
        .expect("valid")
});
/// Pictographs with their modifiers, joiners and variation selectors.
static EMOJI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\p{Extended_Pictographic}\u{1F1E6}-\u{1F1FF}\u{1F3FB}-\u{1F3FF}\u{200D}\u{FE0F}\u{20E3}]+")
        .expect("valid")
});
/// Heading marks, bullets and list numbers at the start of a line.
static LINE_MARK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:#{1,6}\s+|[-*+•]\s+|\d{1,2}[.)]\s+|>\s*)").expect("valid")
});
/// Emphasis and code marks, and underscores that join words.
static INLINE_MARK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*+|`+|~~|(?:^|\s)_+|_+(?:\s|$)").expect("valid"));
static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("valid"));

/// Text as a voice should read it: one paragraph, each line a sentence.
pub fn clean(text: &str, locale: Option<Locale>) -> String {
    let ru = locale == Some(Locale::Ru);
    let text = LINK.replace_all(text, "$1");
    let dot = if ru { " точка " } else { " dot " };
    let text = URL.replace_all(&text, |found: &regex::Captures<'_>| {
        found[1].replace('.', dot)
    });
    let text = EMOJI.replace_all(&text, " ");
    let mut lines = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with("```"))
    {
        let line = LINE_MARK.replace(line, "");
        let line = INLINE_MARK.replace_all(&line, " ");
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let ends = line.ends_with(['.', '!', '?', '…', ':', ';', ',', '—']);
        lines.push(if ends {
            line.to_owned()
        } else {
            format!("{line}.")
        });
    }
    let joined = lines.join(" ");
    let and = if ru { " и " } else { " and " };
    let joined = joined
        .replace("...", "…")
        .replace(" & ", and)
        .replace(" - ", " — ")
        .replace(" -> ", " — ")
        .replace('→', " — ")
        .replace('_', " ");
    let mut out = SPACES.replace_all(&joined, " ").trim().to_owned();
    // A single line keeps its own ending: the clause it came from may go on.
    if lines.len() == 1 && !text.trim_end().ends_with(['.', '!', '?', '…']) && out.ends_with('.')
    {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::clean;
    use sintra_shared::Locale;

    #[test]
    fn markdown_emoji_and_links_are_not_read_aloud() {
        let ru = Some(Locale::Ru);
        assert_eq!(clean("Готово 😀👍🏽 **жирно**", ru), "Готово жирно");
        assert_eq!(
            clean("## Итог\n- первый пункт\n- второй пункт!\n1. Третий", ru),
            "Итог. первый пункт. второй пункт! Третий."
        );
        assert_eq!(
            clean(
                "Смотри [здесь](https://x.ru/a) или https://www.github.com/sintra.",
                ru
            ),
            "Смотри здесь или github точка com."
        );
        assert_eq!(
            clean("Tom & Jerry -> fun", Some(Locale::En)),
            "Tom and Jerry — fun"
        );
    }
}
