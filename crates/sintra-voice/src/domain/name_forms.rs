//! Forms of a Russian name the speaker uses besides the one configured:
//! "Вася" is also called "Васян", "Вась", "Васёк", and talked about as
//! "Васю" or "Васей". Without them a custom name is heard only verbatim.

/// Shortest stem that gets derived forms; shorter stems ("Ая") would
/// produce common words.
const MIN_STEM: usize = 3;

/// Colloquial and vocative calls for a name ending in -я: "вась", "васян",
/// "васек" (ё is normalized to е), "васька".
const CALLS_YA: &[&str] = &["ь", "ян", "ек", "ька"];

/// Case endings of a name ending in -а: "алису", "алисе", "алисы", "алисой".
const CASES_A: &[&str] = &["у", "е", "ы", "ой", "ою"];

/// Case endings of a name ending in -я: "васю", "васе", "васи", "васей".
const CASES_YA: &[&str] = &["ю", "е", "и", "ей", "ею"];

/// Case endings of a name ending in a consonant: "робота", "роботу", "роботом".
const CASES_CONSONANT: &[&str] = &["а", "у", "е", "ом", "ы"];

/// Forms that call the assistant like the name itself does, for a
/// normalized Cyrillic `name`. The vocative stem ("алис") is kept only for
/// stems long enough not to be an ordinary word.
pub fn call_forms(name: &str) -> Vec<String> {
    let Some((stem, last)) = split(name) else {
        return Vec::new();
    };
    match last {
        'я' => CALLS_YA.iter().map(|e| format!("{stem}{e}")).collect(),
        'а' if stem.chars().count() >= MIN_STEM + 1 => vec![stem.to_owned()],
        _ => Vec::new(),
    }
}

/// Inflected forms, which name the assistant inside a phrase without
/// calling it ("поставь песню про Васю").
pub fn case_forms(name: &str) -> Vec<String> {
    let Some((stem, last)) = split(name) else {
        return Vec::new();
    };
    let endings = match last {
        'а' => CASES_A,
        'я' => CASES_YA,
        c if is_consonant(c) => {
            return CASES_CONSONANT
                .iter()
                .map(|e| format!("{name}{e}"))
                .collect();
        }
        _ => return Vec::new(),
    };
    endings.iter().map(|e| format!("{stem}{e}")).collect()
}

/// The name without its last letter and that letter, for a one-word
/// Cyrillic name whose stem is long enough.
fn split(name: &str) -> Option<(&str, char)> {
    if name.contains(' ') || !name.chars().all(is_cyrillic) {
        return None;
    }
    let last = name.chars().last()?;
    let stem = &name[..name.len() - last.len_utf8()];
    (stem.chars().count() >= MIN_STEM).then_some((stem, last))
}

fn is_cyrillic(c: char) -> bool {
    ('а'..='я').contains(&c)
}

fn is_consonant(c: char) -> bool {
    is_cyrillic(c) && !"аеиоуыэюяйьъ".contains(c)
}

#[cfg(test)]
mod tests {
    use super::{call_forms, case_forms};

    #[test]
    fn colloquial_calls_and_cases_come_from_the_name() {
        assert!(call_forms("вася").contains(&"васян".to_owned()));
        assert!(call_forms("вася").contains(&"вась".to_owned()));
        assert_eq!(call_forms("алиса"), ["алис"]);
        assert!(case_forms("вася").contains(&"васю".to_owned()));
        assert!(case_forms("робот").contains(&"роботом".to_owned()));
        assert!(call_forms("сири").is_empty() && case_forms("sintra").is_empty());
    }
}
