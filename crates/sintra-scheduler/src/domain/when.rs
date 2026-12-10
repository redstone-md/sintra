//! Reads the times and durations tools pass: ISO 8601 date-times, with or
//! without an offset, and durations such as `PT5M` or `5m`.

use crate::domain::error::ScheduleError;
use crate::domain::zone::Zone;
use jiff::civil::{DateTime, Time, Weekday};
use jiff::{Span, SpanTotal, Timestamp, Unit};

/// A duration in whole seconds, at least one second. Days and weeks count
/// as 24 hours and 7 days; months and years are refused, since their length
/// depends on the date (a cron pattern expresses them).
pub fn duration_seconds(text: &str) -> Result<u64, ScheduleError> {
    let unreadable = || {
        ScheduleError::Invalid(format!(
            "cannot read the duration {text:?}; use ISO 8601 such as PT10M, P1D or 1h30m"
        ))
    };
    let span: Span = text.trim().parse().map_err(|_| unreadable())?;
    let total = span
        .total(SpanTotal::from(Unit::Second).days_are_24_hours())
        .map_err(|_| unreadable())?;
    if (1.0..u64::MAX as f64).contains(&total) {
        Ok(total as u64)
    } else {
        Err(ScheduleError::Invalid(
            "the duration must be positive".into(),
        ))
    }
}

/// An instant from an ISO 8601 date-time. One with an offset or `Z` is
/// exact; a local one ("2026-12-11T08:00") is read in `zone`, and a time
/// skipped by DST moves forward.
pub fn instant(text: &str, zone: &Zone) -> Result<Timestamp, ScheduleError> {
    let text = text.trim();
    if let Ok(at) = text.parse::<Timestamp>() {
        return Ok(at);
    }
    let local: DateTime = text.parse().map_err(|_| {
        ScheduleError::Invalid(format!(
            "cannot read the time {text:?}; use ISO 8601 such as 2026-12-11T08:00:00+03:00"
        ))
    })?;
    local
        .to_zoned_datetime(zone.tz())
        .map(|z| z.timestamp())
        .map_err(|_| ScheduleError::Invalid(format!("{text} does not exist in {zone}")))
}

/// A time of day, "07:30" or "07:30:00".
pub fn time_of_day(text: &str) -> Result<Time, ScheduleError> {
    text.trim().parse().map_err(|_| {
        ScheduleError::Invalid(format!("cannot read the time of day {text:?}; use HH:MM"))
    })
}

/// A weekday from an English or Russian name or abbreviation.
pub fn weekday(text: &str) -> Result<Weekday, ScheduleError> {
    let name = text.trim().to_lowercase();
    let day = match name.as_str() {
        "mon" | "monday" | "пн" | "понедельник" => Weekday::Monday,
        "tue" | "tuesday" | "вт" | "вторник" => Weekday::Tuesday,
        "wed" | "wednesday" | "ср" | "среда" => Weekday::Wednesday,
        "thu" | "thursday" | "чт" | "четверг" => Weekday::Thursday,
        "fri" | "friday" | "пт" | "пятница" => Weekday::Friday,
        "sat" | "saturday" | "сб" | "суббота" => Weekday::Saturday,
        "sun" | "sunday" | "вс" | "воскресенье" => Weekday::Sunday,
        _ => return Err(ScheduleError::Invalid(format!("unknown weekday {text:?}"))),
    };
    Ok(day)
}

#[cfg(test)]
mod tests {
    use super::{duration_seconds, instant};
    use crate::domain::zone::Zone;

    #[test]
    fn local_times_are_read_in_the_zone_and_offsets_win() {
        let moscow = Zone::parse("Europe/Moscow").unwrap();
        let local = instant("2026-12-11T08:00", &moscow).unwrap();
        assert_eq!(local, "2026-12-11T05:00:00Z".parse().unwrap());
        let exact = instant("2026-12-11T08:00:00+01:00", &moscow).unwrap();
        assert_eq!(exact, "2026-12-11T07:00:00Z".parse().unwrap());
        assert_eq!(duration_seconds("PT5M").unwrap(), 300);
        assert_eq!(duration_seconds("1h 30m").unwrap(), 5_400);
        assert_eq!(duration_seconds("P1W").unwrap(), 604_800);
        assert_eq!(duration_seconds("P1W").unwrap(), 604_800);
        assert!(duration_seconds("-PT5M").is_err());
        assert!(duration_seconds("P1M").is_err());
        assert!(duration_seconds("P1M").is_err());
    }
}
