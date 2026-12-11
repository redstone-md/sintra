//! Dates, times and years in words: «3 марта» is «третьего марта»,
//! «16:30» «шестнадцать тридцать», «в 2026 году» «в две тысячи двадцать
//! шестом году».

use super::numerals::{Case, Gender, cardinal};
use super::ordinals::ordinal;

/// Month names in the genitive, as they follow a day.
pub const MONTHS: [&str; 12] = [
    "января",
    "февраля",
    "марта",
    "апреля",
    "мая",
    "июня",
    "июля",
    "августа",
    "сентября",
    "октября",
    "ноября",
    "декабря",
];

/// Words before a date that leave the day in the nominative:
/// «сегодня третье марта».
const NOMINATIVE_BEFORE: [&str; 6] = [
    "сегодня",
    "завтра",
    "вчера",
    "послезавтра",
    "позавчера",
    "это",
];

/// The month whose genitive name starts `text`, with the byte length.
pub fn month_at(text: &str) -> Option<(usize, usize)> {
    let lower = text.to_lowercase();
    MONTHS.iter().enumerate().find_map(|(i, name)| {
        let rest = lower.strip_prefix(name)?;
        rest.chars()
            .next()
            .is_none_or(|c| !c.is_alphabetic())
            .then_some((i, name.len()))
    })
}

/// The case of a day of the month after the word `before`.
pub fn day_case(before: &str, preposition: Option<Case>) -> Case {
    match preposition {
        Some(case) => case,
        None if NOMINATIVE_BEFORE.contains(&before) || before == "на" || before == "по" => {
            Case::Nominative
        }
        None => Case::Genitive,
    }
}

/// «третьего марта» for day 3 of month index 2.
pub fn day_and_month(day: u64, month: usize, case: Case) -> String {
    format!("{} {}", ordinal(day, Gender::Neuter, case), MONTHS[month])
}

/// A year as an ordinal followed by «год» in `case`: «две тысячи двадцать
/// шестого года».
pub fn year(value: u64, case: Case) -> String {
    let noun = match case {
        Case::Nominative => "год",
        Case::Genitive => "года",
        Case::Dative | Case::Prepositional => "году",
        Case::Instrumental => "годом",
    };
    format!("{} {noun}", ordinal(value, Gender::Masculine, case))
}

/// The case a year takes from the preposition before it: «в 2026 году».
pub fn year_case(before: &str, preposition: Option<Case>) -> Case {
    match (before, preposition) {
        ("в" | "во", _) => Case::Prepositional,
        (_, Some(case)) => case,
        _ => Case::Genitive,
    }
}

/// «16:30» as «шестнадцать тридцать»; minutes under ten as «ноль пять».
pub fn time(hours: u64, minutes: u64, case: Case) -> String {
    let hours = cardinal(hours, Gender::Masculine, case);
    let minutes = match minutes {
        0 => "ноль ноль".to_owned(),
        1..=9 => format!(
            "ноль {}",
            cardinal(minutes, Gender::Feminine, Case::Nominative)
        ),
        _ => cardinal(minutes, Gender::Feminine, case),
    };
    format!("{hours} {minutes}")
}

/// A numeric date «03.03.2026» or «3.3.26».
pub fn numeric_date(day: u64, month: u64, year_value: Option<u64>, case: Case) -> Option<String> {
    if !(1..=31).contains(&day) || !(1..=12).contains(&month) {
        return None;
    }
    let mut out = day_and_month(day, month as usize - 1, case);
    if let Some(mut y) = year_value {
        if y < 100 {
            y += 2000;
        }
        out.push(' ');
        out.push_str(&year(y, Case::Genitive));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::{numeric_date, time};
    use crate::domain::text::ru::numerals::Case;

    #[test]
    fn dates_and_times_read_as_people_say_them() {
        assert_eq!(
            numeric_date(3, 3, Some(2026), Case::Genitive).unwrap(),
            "третьего марта две тысячи двадцать шестого года"
        );
        assert_eq!(time(16, 30, Case::Genitive), "шестнадцати тридцати");
        assert_eq!(time(9, 5, Case::Nominative), "девять ноль пять");
        assert!(numeric_date(31, 13, None, Case::Genitive).is_none());
    }
}
