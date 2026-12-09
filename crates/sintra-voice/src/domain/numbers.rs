//! Reads numbers 0-100 from transcripts. Speech recognizers write "сорок пять" or
//! "forty five" rather than digits, so both forms are accepted.

const RU_UNITS: &[(&str, u32)] = &[
    ("ноль", 0),
    ("один", 1),
    ("одна", 1),
    ("два", 2),
    ("две", 2),
    ("три", 3),
    ("четыре", 4),
    ("пять", 5),
    ("шесть", 6),
    ("семь", 7),
    ("восемь", 8),
    ("девять", 9),
];
const RU_TEENS: &[(&str, u32)] = &[
    ("десять", 10),
    ("одиннадцать", 11),
    ("двенадцать", 12),
    ("тринадцать", 13),
    ("четырнадцать", 14),
    ("пятнадцать", 15),
    ("шестнадцать", 16),
    ("семнадцать", 17),
    ("восемнадцать", 18),
    ("девятнадцать", 19),
    ("сто", 100),
];
const RU_TENS: &[(&str, u32)] = &[
    ("двадцать", 20),
    ("тридцать", 30),
    ("сорок", 40),
    ("пятьдесят", 50),
    ("шестьдесят", 60),
    ("семьдесят", 70),
    ("восемьдесят", 80),
    ("девяносто", 90),
];
const EN_UNITS: &[(&str, u32)] = &[
    ("zero", 0),
    ("one", 1),
    ("two", 2),
    ("three", 3),
    ("four", 4),
    ("five", 5),
    ("six", 6),
    ("seven", 7),
    ("eight", 8),
    ("nine", 9),
];
const EN_TEENS: &[(&str, u32)] = &[
    ("ten", 10),
    ("eleven", 11),
    ("twelve", 12),
    ("thirteen", 13),
    ("fourteen", 14),
    ("fifteen", 15),
    ("sixteen", 16),
    ("seventeen", 17),
    ("eighteen", 18),
    ("nineteen", 19),
    ("hundred", 100),
];
const EN_TENS: &[(&str, u32)] = &[
    ("twenty", 20),
    ("thirty", 30),
    ("forty", 40),
    ("fifty", 50),
    ("sixty", 60),
    ("seventy", 70),
    ("eighty", 80),
    ("ninety", 90),
];

fn lookup(table: &[(&str, u32)], word: &str) -> Option<u32> {
    table.iter().find(|(w, _)| *w == word).map(|(_, v)| *v)
}

fn word_value(word: &str) -> Option<(u32, bool)> {
    let word = word.trim_end_matches('%');
    if let Ok(n) = word.parse::<u32>() {
        return Some((n, false));
    }
    if let Some(v) = lookup(RU_TENS, word).or_else(|| lookup(EN_TENS, word)) {
        return Some((v, true));
    }
    lookup(RU_UNITS, word)
        .or_else(|| lookup(RU_TEENS, word))
        .or_else(|| lookup(EN_UNITS, word))
        .or_else(|| lookup(EN_TEENS, word))
        .map(|v| (v, false))
}

/// Finds the first number in the tokens. A tens word followed by a unit is summed:
/// "сорок пять" and "forty-five" give 45.
pub fn first_number(tokens: &[&str]) -> Option<u32> {
    let parts: Vec<&str> = tokens.iter().flat_map(|t| t.split('-')).collect();
    let start = parts.iter().position(|w| word_value(w).is_some())?;
    let (value, is_tens) = word_value(parts[start])?;
    if is_tens
        && let Some((unit, false)) = parts.get(start + 1).and_then(|w| word_value(w))
        && unit < 10
    {
        return Some(value + unit);
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::first_number;

    #[test]
    fn reads_digits_and_spoken_numbers() {
        assert_eq!(first_number(&["громкость", "40"]), Some(40));
        assert_eq!(first_number(&["громкость", "сорок", "пять"]), Some(45));
        assert_eq!(first_number(&["volume", "forty-five"]), Some(45));
        assert_eq!(first_number(&["volume", "seven"]), Some(7));
        assert_eq!(first_number(&["громче"]), None);
    }
}
