//! Numbers and dates worded for reading aloud in Russian or English.

use jiff::civil::{Date, Weekday};
use sintra_shared::Locale;

const WEEKDAYS_EN: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const WEEKDAYS_RU: [&str; 7] = [
    "понедельник",
    "вторник",
    "среда",
    "четверг",
    "пятница",
    "суббота",
    "воскресенье",
];
const MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
/// Genitive, as in "10 декабря".
const MONTHS_RU: [&str; 12] = [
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

/// `value` rounded to at most `decimals` places without trailing zeros,
/// with a decimal comma in Russian.
pub(crate) fn number(value: f64, decimals: usize, locale: Locale) -> String {
    let mut text = format!("{value:.decimals$}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').to_owned();
    }
    if text == "-0" {
        text = "0".into();
    }
    match locale {
        Locale::En => text,
        Locale::Ru => text.replace('.', ","),
    }
}

/// The weekday's name.
pub(crate) fn weekday(day: Weekday, locale: Locale) -> &'static str {
    let index = usize::from(day.to_monday_zero_offset().unsigned_abs());
    match locale {
        Locale::En => WEEKDAYS_EN[index],
        Locale::Ru => WEEKDAYS_RU[index],
    }
}

/// "Thursday, 10 December" or "четверг, 10 декабря".
pub(crate) fn date(date: Date, locale: Locale) -> String {
    let month = usize::from(date.month().unsigned_abs()) - 1;
    let name = match locale {
        Locale::En => MONTHS_EN[month],
        Locale::Ru => MONTHS_RU[month],
    };
    format!("{}, {} {name}", weekday(date.weekday(), locale), date.day())
}

#[cfg(test)]
mod tests {
    use super::{date, number};
    use sintra_shared::Locale;

    #[test]
    fn numbers_and_dates_read_naturally() {
        assert_eq!(number(2.50, 2, Locale::Ru), "2,5");
        assert_eq!(number(-0.2, 0, Locale::En), "0");
        assert_eq!(number(1234.0, 2, Locale::En), "1234");
        let day = jiff::civil::date(2026, 12, 10);
        assert_eq!(date(day, Locale::Ru), "четверг, 10 декабря");
        assert_eq!(date(day, Locale::En), "Thursday, 10 December");
    }
}
