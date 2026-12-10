//! Durations, times and plurals in Russian and English.

use crate::domain::zone::Zone;
use jiff::Timestamp;
use sintra_shared::Locale;

/// Picks `en` or `ru` by locale.
pub(crate) fn pick<'a>(locale: Locale, en: &'a str, ru: &'a str) -> &'a str {
    match locale {
        Locale::Ru => ru,
        Locale::En => en,
    }
}

/// The Russian form for `n`: one (1, 21), few (2–4, 22–24) or many.
fn russian<'a>(n: u64, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    match (n % 10, n % 100) {
        (1, r) if r != 11 => one,
        (2..=4, r) if !(12..=14).contains(&r) => few,
        _ => many,
    }
}

/// `n` with its unit word.
fn count(n: u64, locale: Locale, en: (&str, &str), ru: (&str, &str, &str)) -> String {
    let word = match locale {
        Locale::En if n == 1 => en.0,
        Locale::En => en.1,
        Locale::Ru => russian(n, ru.0, ru.1, ru.2),
    };
    format!("{n} {word}")
}

/// A duration in words: "1 hour 30 minutes", "5 минут", "45 секунд". Seconds
/// are left out once the duration reaches an hour.
pub fn duration(seconds: u64, locale: Locale) -> String {
    let (hours, minutes, secs) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    let mut parts = Vec::new();
    if hours > 0 {
        parts.push(count(
            hours,
            locale,
            ("hour", "hours"),
            ("час", "часа", "часов"),
        ));
    }
    if minutes > 0 {
        parts.push(count(
            minutes,
            locale,
            ("minute", "minutes"),
            ("минуту", "минуты", "минут"),
        ));
    }
    if (secs > 0 && hours == 0) || parts.is_empty() {
        parts.push(count(
            secs,
            locale,
            ("second", "seconds"),
            ("секунду", "секунды", "секунд"),
        ));
    }
    parts.join(" ")
}

/// A local date and time, "2026-12-11 08:00".
pub fn local_time(at: Timestamp, zone: &Zone) -> String {
    at.to_zoned_datetime(zone.tz())
        .strftime("%Y-%m-%d %H:%M")
        .to_string()
}

/// A local time of day, "08:00".
pub fn clock(at: Timestamp, zone: &Zone) -> String {
    at.to_zoned_datetime(zone.tz())
        .strftime("%H:%M")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::duration;
    use sintra_shared::Locale;

    #[test]
    fn durations_use_the_right_plural() {
        assert_eq!(duration(300, Locale::Ru), "5 минут");
        assert_eq!(duration(60, Locale::Ru), "1 минуту");
        assert_eq!(duration(5_400, Locale::Ru), "1 час 30 минут");
        assert_eq!(duration(22 * 60, Locale::Ru), "22 минуты");
        assert_eq!(duration(3_600, Locale::En), "1 hour");
        assert_eq!(duration(90, Locale::En), "1 minute 30 seconds");
    }
}
