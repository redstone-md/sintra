//! Russian ordinals: «первый», «двадцать пятого», «двухтысячный».

use super::numerals::{Case, Gender, cardinal};

/// Ordinal stems for 1-19, the tens and the hundreds: «перв», «двадцат».
const ORDINAL_SMALL: [&str; 20] = [
    "нулев",
    "перв",
    "втор",
    "трет",
    "четвёрт",
    "пят",
    "шест",
    "седьм",
    "восьм",
    "девят",
    "десят",
    "одиннадцат",
    "двенадцат",
    "тринадцат",
    "четырнадцат",
    "пятнадцат",
    "шестнадцат",
    "семнадцат",
    "восемнадцат",
    "девятнадцат",
];
const ORDINAL_TENS: [&str; 8] = [
    "двадцат",
    "тридцат",
    "сороков",
    "пятидесят",
    "шестидесят",
    "семидесят",
    "восьмидесят",
    "девяност",
];
const ORDINAL_HUNDREDS: [&str; 9] = [
    "сот",
    "двухсот",
    "трёхсот",
    "четырёхсот",
    "пятисот",
    "шестисот",
    "семисот",
    "восьмисот",
    "девятисот",
];

/// `n` as an ordinal adjective: «двадцать пятого», «две тысячи двадцать
/// шестой». Only the last word declines; round thousands fuse into one
/// word («двухтысячный»).
pub fn ordinal(n: u64, gender: Gender, case: Case) -> String {
    let (stem, prefix) = ordinal_parts(n);
    let soft = stem == "трет";
    let stressed =
        matches!(stem.as_str(), "втор" | "шест" | "седьм" | "восьм") || stem.ends_with("ов");
    let ending = adjective_ending(gender, case, soft, stressed);
    let last = format!("{stem}{ending}");
    if prefix == 0 {
        last
    } else {
        format!(
            "{} {last}",
            cardinal(prefix, Gender::Masculine, Case::Nominative)
        )
    }
}

/// The ordinal stem of the last non-zero part and the cardinal before it.
fn ordinal_parts(n: u64) -> (String, u64) {
    if n > 0 && n.is_multiple_of(1000) {
        let thousands = n / 1000;
        let (head, count) = (thousands / 1000 * 1000, thousands % 1000);
        let fused = if count == 1 {
            String::new()
        } else {
            cardinal(count, Gender::Masculine, Case::Genitive).replace(' ', "")
        };
        return (format!("{fused}тысячн"), head * 1000);
    }
    let small = n % 100;
    if small == 0 {
        return (
            ORDINAL_HUNDREDS[(n % 1000 / 100 - 1) as usize].to_owned(),
            n / 1000 * 1000,
        );
    }
    if small < 20 {
        return (ORDINAL_SMALL[small as usize].to_owned(), n - small);
    }
    if small.is_multiple_of(10) {
        return (
            ORDINAL_TENS[(small / 10 - 2) as usize].to_owned(),
            n - small,
        );
    }
    (
        ORDINAL_SMALL[(small % 10) as usize].to_owned(),
        n - small % 10,
    )
}

/// Adjective endings: hard stems («первый»), «третий» and stressed-ending
/// stems («второй», «сороковой»).
fn adjective_ending(gender: Gender, case: Case, soft: bool, stressed: bool) -> &'static str {
    use Case::*;
    use Gender::*;
    match (gender, case, soft) {
        (Masculine, Nominative, true) => "ий",
        (Masculine, Nominative, false) if stressed => "ой",
        (Masculine, Nominative, false) => "ый",
        (Feminine, Nominative, true) => "ья",
        (Feminine, Nominative, false) => "ая",
        (Neuter, Nominative, true) => "ье",
        (Neuter, Nominative, false) => "ое",
        (Feminine, Genitive | Dative | Prepositional, true) => "ьей",
        (Feminine, Instrumental, true) => "ьей",
        (Feminine, _, false) => "ой",
        (_, Genitive, true) => "ьего",
        (_, Genitive, false) => "ого",
        (_, Dative, true) => "ьему",
        (_, Dative, false) => "ому",
        (_, Instrumental, true) => "ьим",
        (_, Instrumental, false) => "ым",
        (_, Prepositional, true) => "ьем",
        (_, Prepositional, false) => "ом",
    }
}

#[cfg(test)]
mod tests {
    use super::ordinal;
    use crate::domain::text::ru::numerals::{Case, Gender, cardinal};

    /// Numbers agree with what they count and decline after prepositions.
    #[test]
    fn numerals_decline_by_case_and_gender() {
        let n = |v, g, c| cardinal(v, g, c);
        assert_eq!(n(21, Gender::Feminine, Case::Nominative), "двадцать одна");
        assert_eq!(n(2, Gender::Feminine, Case::Nominative), "две");
        assert_eq!(
            n(1250, Gender::Masculine, Case::Nominative),
            "тысяча двести пятьдесят"
        );
        assert_eq!(n(5, Gender::Masculine, Case::Genitive), "пяти");
        assert_eq!(n(3, Gender::Masculine, Case::Dative), "трём");
        assert_eq!(
            n(2_000_000, Gender::Masculine, Case::Nominative),
            "два миллиона"
        );
        assert_eq!(n(40, Gender::Masculine, Case::Instrumental), "сорока");
        assert_eq!(ordinal(3, Gender::Neuter, Case::Genitive), "третьего");
        assert_eq!(
            ordinal(2026, Gender::Masculine, Case::Prepositional),
            "две тысячи двадцать шестом"
        );
        assert_eq!(
            ordinal(2000, Gender::Masculine, Case::Genitive),
            "двухтысячного"
        );
        assert_eq!(
            ordinal(40, Gender::Masculine, Case::Nominative),
            "сороковой"
        );
        assert_eq!(ordinal(2, Gender::Feminine, Case::Nominative), "вторая");
    }
}
