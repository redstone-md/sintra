//! Words a Russian voice cannot read as written: abbreviations with dots,
//! acronyms in capitals and Latin words.

use super::latin;
use regex::Regex;
use sintra_shared::abbreviation as lookup;
use std::sync::LazyLock;

/// A Latin word, a Cyrillic word or a run of dotted abbreviation letters
/// («т. е.», «ул.»).
static WORD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\p{Cyrillic}{1,6}\.\s?){1,3}|[A-Za-z][A-Za-z']*(?:-[A-Za-z]+)*|\p{Cyrillic}+")
        .expect("valid")
});

/// Acronyms said as words rather than letter by letter.
const SAID_AS_WORDS: &[&str] = &[
    "НАТО",
    "ООН",
    "МИД",
    "ГОСТ",
    "ВУЗ",
    "ТАСС",
    "МХАТ",
    "ЗАГС",
    "ГУМ",
    "ЦУМ",
    "СМИ",
    "ОМОН",
    "ВОЗ",
    "НИИ",
    "РАН",
    "ЮНЕСКО",
];

/// How Russian letters are named when an acronym is spelt.
fn letter_name(c: char) -> &'static str {
    match c {
        'А' => "а",
        'Б' => "бэ",
        'В' => "вэ",
        'Г' => "гэ",
        'Д' => "дэ",
        'Е' => "е",
        'Ё' => "ё",
        'Ж' => "жэ",
        'З' => "зэ",
        'И' => "и",
        'Й' => "й",
        'К' => "ка",
        'Л' => "эль",
        'М' => "эм",
        'Н' => "эн",
        'О' => "о",
        'П' => "пэ",
        'Р' => "эр",
        'С' => "эс",
        'Т' => "тэ",
        'У' => "у",
        'Ф' => "эф",
        'Х' => "ха",
        'Ц' => "цэ",
        'Ч' => "чэ",
        'Ш' => "ша",
        'Щ' => "ща",
        'Ы' => "ы",
        'Э' => "э",
        'Ю' => "ю",
        'Я' => "я",
        _ => "",
    }
}

/// Expands abbreviations and acronyms and writes Latin words in Cyrillic.
pub fn expand(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut last = 0;
    for found in WORD.find_iter(text) {
        out.push_str(&text[last..found.start()]);
        last = found.end();
        let word = found.as_str();
        let after = &text[found.end()..];
        let previous = out
            .split(|c: char| !c.is_alphabetic())
            .rfind(|w| !w.is_empty())
            .unwrap_or("")
            .to_lowercase();
        out.push_str(&read(word, after, &previous));
    }
    out.push_str(&text[last..]);
    out
}

fn read(word: &str, after: &str, previous: &str) -> String {
    if word.contains('.') {
        if let Some(spoken) = abbreviation(word, after, previous) {
            return spoken;
        }
        // Words that end sentences, or abbreviations one after another.
        let pieces: Vec<&str> = word.split_inclusive(char::is_whitespace).collect();
        let mut out = String::new();
        for (i, piece) in pieces.iter().enumerate() {
            let next = pieces.get(i + 1).copied().unwrap_or(after);
            if let Some(spoken) = abbreviation(piece, next, previous) {
                out.push_str(&spoken);
                continue;
            }
            let core = piece.trim_end().trim_end_matches('.');
            out.push_str(&plain(core, previous));
            out.push_str(&piece[core.len()..]);
        }
        return out;
    }
    plain(word, previous)
}

fn plain(word: &str, previous: &str) -> String {
    if word.starts_with(|c: char| c.is_ascii_alphabetic()) {
        let located = matches!(previous, "в" | "во" | "на" | "о" | "об" | "при");
        if let Some(declined) = latin::prepositional(word).filter(|_| located) {
            return declined;
        }
        return latin::to_cyrillic(word);
    }
    let letters = word.chars().count();
    if letters >= 2 && word.chars().all(char::is_uppercase) {
        if letters > 5 || SAID_AS_WORDS.contains(&word) {
            return word.to_lowercase();
        }
        return word.chars().map(letter_name).collect::<Vec<_>>().join("-");
    }
    word.to_owned()
}

/// Place words in the prepositional case, after «в» and «на».
const PLACES: [(&str, &str); 7] = [
    ("улица", "улице"),
    ("площадь", "площади"),
    ("проспект", "проспекте"),
    ("переулок", "переулке"),
    ("область", "области"),
    ("дом", "доме"),
    ("город", "городе"),
];

/// A dotted abbreviation; the dot stays when a sentence ends with it.
fn abbreviation(written: &str, after: &str, previous: &str) -> Option<String> {
    let found = lookup(written)?;
    let next = after.trim_start().chars().next();
    let spoken = match found.written {
        "г." if next.is_some_and(char::is_uppercase) => "город",
        _ if found.spoken.is_empty() => return Some(written.to_owned()),
        _ => found.spoken,
    };
    let spoken = match PLACES.iter().find(|(word, _)| *word == spoken) {
        Some((_, located)) if matches!(previous, "в" | "во" | "на") => located,
        _ => spoken,
    };
    let ends = next.is_none() || (!found.before_name && next.is_some_and(char::is_uppercase));
    let space = if written.ends_with(char::is_whitespace) {
        " "
    } else {
        ""
    };
    let dot = if ends { "." } else { "" };
    Some(format!("{spoken}{dot}{space}"))
}

#[cfg(test)]
mod tests {
    use super::expand;

    #[test]
    fn abbreviations_acronyms_and_latin_words_are_spelt_out() {
        assert_eq!(expand("Все цифры, т. е. ноль"), "Все цифры, то есть ноль");
        assert_eq!(expand("Офис на ул. Тверской"), "Офис на улице Тверской");
        assert_eq!(expand("Новости BBC и МГУ"), "Новости би-би-си и эм-гэ-у");
        assert_eq!(
            expand("Хлеб, молоко и т.д. Потом"),
            "Хлеб, молоко и так далее. Потом"
        );
        assert_eq!(
            expand("Это НАТО. Учусь в МГУ."),
            "Это нато. Учусь в эм-гэ-у."
        );
    }
}
