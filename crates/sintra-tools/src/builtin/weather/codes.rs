//! WMO weather interpretation codes, as Open-Meteo reports them.

use crate::builtin::common::say::{Phrase, phrase};

/// The wording of a WMO code.
pub(crate) fn describe(code: u8) -> Phrase {
    match code {
        0 => phrase("clear sky", "ясно"),
        1 => phrase("mainly clear", "преимущественно ясно"),
        2 => phrase("partly cloudy", "переменная облачность"),
        3 => phrase("overcast", "пасмурно"),
        45 | 48 => phrase("fog", "туман"),
        51 | 53 | 55 => phrase("drizzle", "морось"),
        56 | 57 => phrase("freezing drizzle", "ледяная морось"),
        61 => phrase("light rain", "небольшой дождь"),
        63 => phrase("rain", "дождь"),
        65 => phrase("heavy rain", "сильный дождь"),
        66 | 67 => phrase("freezing rain", "ледяной дождь"),
        71 => phrase("light snow", "небольшой снег"),
        73 => phrase("snow", "снег"),
        75 => phrase("heavy snow", "сильный снег"),
        77 => phrase("snow grains", "снежная крупа"),
        80 => phrase("light showers", "небольшой ливень"),
        81 => phrase("rain showers", "ливень"),
        82 => phrase("violent showers", "сильный ливень"),
        85 | 86 => phrase("snow showers", "снегопад"),
        95 => phrase("thunderstorm", "гроза"),
        96 | 99 => phrase("thunderstorm with hail", "гроза с градом"),
        _ => phrase("unknown weather", "погода неизвестна"),
    }
}
