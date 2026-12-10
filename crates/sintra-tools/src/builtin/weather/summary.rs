//! Forecasts worded as short sentences that read well aloud.

use super::codes::describe;
use super::forecast::{Daily, Forecast};
use crate::builtin::common::say::phrase;
use crate::builtin::common::spoken::{date, number};
use sintra_shared::Locale;

/// The weather now, with today's range.
pub(crate) fn now(place: &str, forecast: &Forecast, locale: Locale) -> String {
    let c = &forecast.current;
    let t = |v: f64| number(v, 0, locale);
    let mut text = match locale {
        Locale::En => format!(
            "{place} now: {} °C, feels like {} °C, {}, wind {} m/s, humidity {}%.",
            t(c.temperature_2m),
            t(c.apparent_temperature),
            describe(c.weather_code).en,
            t(c.wind_speed_10m),
            t(c.relative_humidity_2m),
        ),
        Locale::Ru => format!(
            "{place}, сейчас: {} °C, ощущается как {} °C, {}, ветер {} м/с, влажность {}%.",
            t(c.temperature_2m),
            t(c.apparent_temperature),
            describe(c.weather_code).ru,
            t(c.wind_speed_10m),
            t(c.relative_humidity_2m),
        ),
    };
    if let Some(today) = day(&forecast.daily, 0, locale) {
        text.push(' ');
        text.push_str(&today);
    }
    text
}

/// One line per day from `from` (0 is today) for `days` days.
pub(crate) fn days(place: &str, daily: &Daily, from: usize, days: usize, locale: Locale) -> String {
    let heading = phrase("Forecast for", "Прогноз для").get(locale);
    let mut text = format!("{heading} {place}:");
    for index in from..from + days {
        if let Some(line) = day(daily, index, locale) {
            text.push('\n');
            text.push_str(&line);
        }
    }
    text
}

/// "Tomorrow (Friday, 11 December): -5 to -1 °C, snow, precipitation 70%,
/// wind up to 6 m/s."
fn day(daily: &Daily, index: usize, locale: Locale) -> Option<String> {
    let when = daily.time.get(index)?;
    let min = (*daily.temperature_2m_min.get(index)?)?;
    let max = (*daily.temperature_2m_max.get(index)?)?;
    let t = |v: f64| number(v, 0, locale);
    let label = match (index, when.parse::<jiff::civil::Date>()) {
        (0, _) => phrase("Today", "Сегодня").get(locale).to_owned(),
        (1, _) => phrase("Tomorrow", "Завтра").get(locale).to_owned(),
        (_, Ok(day)) => capitalize(&date(day, locale)),
        (_, Err(_)) => when.clone(),
    };
    let mut line = match locale {
        Locale::En => format!("{label}: {} to {} °C", t(min), t(max)),
        Locale::Ru => format!("{label}: от {} до {} °C", t(min), t(max)),
    };
    if let Some(Some(code)) = daily.weather_code.get(index) {
        line.push_str(&format!(", {}", describe(*code).get(locale)));
    }
    if let Some(Some(chance)) = daily.precipitation_probability_max.get(index)
        && *chance >= 20.0
    {
        let what = phrase("chance of precipitation", "вероятность осадков").get(locale);
        line.push_str(&format!(", {what} {}%", t(*chance)));
    }
    if let Some(Some(wind)) = daily.wind_speed_10m_max.get(index) {
        line.push_str(&match locale {
            Locale::En => format!(", wind up to {} m/s", t(*wind)),
            Locale::Ru => format!(", ветер до {} м/с", t(*wind)),
        });
    }
    line.push('.');
    Some(line)
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{days, now};
    use crate::builtin::weather::forecast::Forecast;
    use sintra_shared::Locale;

    fn forecast() -> Forecast {
        serde_json::from_str(include_str!("fixtures/forecast.json")).unwrap()
    }

    #[test]
    fn the_current_weather_reads_as_one_sentence() {
        assert_eq!(
            now("Москва, Россия", &forecast(), Locale::Ru),
            "Москва, Россия, сейчас: -3 °C, ощущается как -8 °C, небольшой снег, ветер 4 м/с, \
             влажность 86%. Сегодня: от -6 до -2 °C, небольшой снег, вероятность осадков 70%, \
             ветер до 6 м/с."
        );
    }

    #[test]
    fn a_forecast_names_the_days() {
        let text = days("Moscow, Russia", &forecast().daily, 1, 2, Locale::En);
        assert_eq!(
            text,
            "Forecast for Moscow, Russia:\n\
             Tomorrow: -9 to -5 °C, overcast, wind up to 3 m/s.\n\
             Saturday, 12 December: -4 to 1 °C, rain, chance of precipitation 85%, wind up to 8 m/s."
        );
    }
}
