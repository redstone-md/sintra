//! Abbreviations that end in a dot, shared by the core, which cuts replies
//! into sentences for speech, and the speech engine, which reads them out.
//!
//! A dot after «ул.» or «т.е.» is no sentence end: cutting there made the
//! voice drop its pitch and pause in the middle of a phrase.

/// One abbreviation and how it is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Abbreviation {
    /// Lower case, with its dots and without spaces: «т.е.».
    pub written: &'static str,
    /// The words it stands for; empty when they depend on the context
    /// («г.» is «год» after a number and «город» before a name).
    pub spoken: &'static str,
    /// Usually followed by a name or a number, so a capital letter after
    /// it does not start a sentence («ул. Тверская», «А. С. Пушкин»).
    pub before_name: bool,
}

const fn abbr(written: &'static str, spoken: &'static str, before_name: bool) -> Abbreviation {
    Abbreviation {
        written,
        spoken,
        before_name,
    }
}

/// Russian and English abbreviations, longest first where one is the end
/// of another («н.э.» before «э.»).
pub const ABBREVIATIONS: &[Abbreviation] = &[
    abbr("т.е.", "то есть", false),
    abbr("т.к.", "так как", false),
    abbr("т.д.", "так далее", false),
    abbr("т.п.", "тому подобное", false),
    abbr("т.н.", "так называемый", false),
    abbr("н.э.", "нашей эры", false),
    abbr("напр.", "например", false),
    abbr("др.", "другие", false),
    abbr("пр.", "прочее", false),
    abbr("см.", "смотри", false),
    abbr("ср.", "сравни", false),
    abbr("ок.", "около", false),
    abbr("макс.", "максимум", false),
    abbr("мин.", "", false),
    abbr("сек.", "", false),
    abbr("руб.", "", false),
    abbr("коп.", "", false),
    abbr("тыс.", "", false),
    abbr("млн.", "", false),
    abbr("млрд.", "", false),
    abbr("ул.", "улица", true),
    abbr("пл.", "площадь", true),
    abbr("просп.", "проспект", true),
    abbr("пер.", "переулок", true),
    abbr("обл.", "область", true),
    abbr("г.", "", true),
    abbr("гг.", "", false),
    abbr("д.", "дом", true),
    abbr("кв.", "квартира", true),
    abbr("им.", "имени", true),
    abbr("св.", "святого", true),
    abbr("проф.", "профессор", true),
    abbr("акад.", "академик", true),
    abbr("доц.", "доцент", true),
    abbr("стр.", "страница", true),
    abbr("гл.", "глава", true),
    abbr("рис.", "рисунок", true),
    abbr("табл.", "таблица", true),
    abbr("англ.", "английский", false),
    abbr("рус.", "русский", false),
    abbr("mr.", "", true),
    abbr("mrs.", "", true),
    abbr("dr.", "", true),
    abbr("st.", "", true),
    abbr("no.", "", true),
    abbr("vs.", "", true),
    abbr("e.g.", "", false),
    abbr("i.e.", "", false),
    abbr("etc.", "", false),
];

/// The abbreviation `written` is, compared without case and spaces.
pub fn abbreviation(written: &str) -> Option<&'static Abbreviation> {
    let compact: String = written
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase();
    ABBREVIATIONS.iter().find(|a| a.written == compact)
}

/// The abbreviation `text` ends with, compared without case and spaces
/// («т. е.» is «т.е.»), if its first letter starts a word.
pub fn abbreviation_at_end(text: &str) -> Option<&'static Abbreviation> {
    let tail: String = text
        .chars()
        .rev()
        .take(12)
        .filter(|c| !c.is_whitespace())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<String>()
        .to_lowercase();
    ABBREVIATIONS.iter().find(|a| {
        tail.ends_with(a.written) && {
            // The letter before the abbreviation must not belong to a word:
            // «код.» does not end in «д.».
            let start = text.trim_end().len() - spaced_len(text, a.written);
            text[..start]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphabetic())
        }
    })
}

/// Bytes at the end of `text` that spell `written` with optional spaces.
fn spaced_len(text: &str, written: &str) -> usize {
    let trimmed = text.trim_end();
    let mut wanted = written.chars().rev().filter(|c| !c.is_whitespace()).count();
    let mut bytes = 0;
    for c in trimmed.chars().rev() {
        if wanted == 0 {
            break;
        }
        bytes += c.len_utf8();
        if !c.is_whitespace() {
            wanted -= 1;
        }
    }
    bytes
}

/// Whether a dot that ends `before` ends a sentence, given the first
/// character after the white space that follows it. A lower-case letter or
/// a digit continues the sentence; so does a capital after an initial
/// («А. С. Пушкин») or an abbreviation that precedes names («ул. Тверская»).
pub fn ends_sentence(before: &str, next: Option<char>) -> bool {
    let Some(next) = next else {
        return true;
    };
    if next.is_lowercase() || next.is_ascii_digit() {
        return false;
    }
    let trimmed = before.trim_end().trim_end_matches('.');
    let last_word = trimmed
        .rsplit(|c: char| c.is_whitespace())
        .next()
        .unwrap_or("");
    let initial = last_word.chars().count() == 1 && last_word.chars().all(char::is_uppercase);
    !initial && !abbreviation_at_end(before).is_some_and(|a| a.before_name)
}

/// Splits text into sentences after `.`, `!`, `?` or `…` and white space,
/// keeping abbreviations and initials inside their sentence.
pub fn sentences(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let Some(&(_, space)) = chars.peek() else {
            break;
        };
        if !matches!(c, '.' | '!' | '?' | '…') || !space.is_whitespace() {
            continue;
        }
        let end = i + c.len_utf8();
        let next = text[end..].trim_start().chars().next();
        if c != '.' || ends_sentence(&text[start..end], next) {
            parts.push(text[start..end].trim());
            start = end;
        }
    }
    parts.push(text[start..].trim());
    parts.retain(|p| !p.is_empty());
    parts
}

#[cfg(test)]
mod tests {
    use super::{abbreviation_at_end, ends_sentence, sentences};

    #[test]
    fn dots_of_abbreviations_and_initials_do_not_end_sentences() {
        assert!(!ends_sentence("Встретимся на ул.", Some('Т')));
        assert!(!ends_sentence("Это стихи А.", Some('С')));
        assert!(!ends_sentence("Все цифры, т. е.", Some('в')));
        assert!(ends_sentence("Купи хлеб, молоко и т.д.", Some('П')));
        assert!(ends_sentence("Готово.", Some('Ч')));
        assert!(ends_sentence("Готово.", None));
        assert_eq!(abbreviation_at_end("т. е.").unwrap().spoken, "то есть");
        assert!(abbreviation_at_end("код.").is_none());
        assert_eq!(
            sentences("Офис на ул. Тверской, д. 5. Приходите! А. С. Пушкин тут."),
            [
                "Офис на ул. Тверской, д. 5.",
                "Приходите!",
                "А. С. Пушкин тут."
            ]
        );
    }
}
