//! Amounts with what they count: units, money and decimal fractions.

use super::nouns::{CENT, DOLLAR, EURO, KOPECK, Noun, RUBLE, Unit};
use super::numerals::{Case, Gender, cardinal, counted};

/// Whether text after an abbreviation's dot starts a new sentence.
pub fn sentence_ends(after: &str) -> bool {
    let next = after.trim_start().chars().next();
    next.is_none_or(|c| c.is_uppercase())
}

pub fn with_unit(
    value: u64,
    fraction: Option<&str>,
    unit: &Unit,
    case: Case,
    ends: bool,
) -> String {
    let mut words = match (fraction, money_unit(unit.noun)) {
        (Some(cents), Some(_)) if cents.len() == 2 => money(value, Some(cents), unit.noun, case),
        (Some(fraction), _) => format!(
            "{} {}",
            decimal(value, fraction, case),
            unit.noun.genitive_singular()
        ),
        (None, _) => counted(value, unit.noun, case),
    };
    if !unit.tail.is_empty() {
        words.push(' ');
        words.push_str(unit.tail);
    }
    if ends {
        words.push('.');
    }
    words
}

/// The coin of a currency: копейки for roubles, cents otherwise.
fn money_unit(noun: &Noun) -> Option<&'static Noun> {
    if std::ptr::eq(noun, &RUBLE) {
        Some(&KOPECK)
    } else if std::ptr::eq(noun, &DOLLAR) || std::ptr::eq(noun, &EURO) {
        Some(&CENT)
    } else {
        None
    }
}

pub fn money(value: u64, fraction: Option<&str>, noun: &'static Noun, case: Case) -> String {
    let main = counted(value, noun, case);
    match (
        fraction.and_then(|f| f.parse::<u64>().ok()),
        money_unit(noun),
    ) {
        (Some(cents), Some(coin)) if cents > 0 => format!("{main} {}", counted(cents, coin, case)),
        _ => main,
    }
}

/// «3,5» as «три целых пять десятых».
pub fn decimal(whole: u64, fraction: &str, case: Case) -> String {
    let digits = fraction.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let Ok(part) = digits.parse::<u64>() else {
        return cardinal(whole, Gender::Feminine, case);
    };
    let one = |n: u64| n % 10 == 1 && n % 100 != 11;
    let whole_word = match (case, one(whole)) {
        (Case::Nominative, true) => "целая",
        (_, true) => "целой",
        _ => "целых",
    };
    let denominator = ["десят", "сот", "тысячн", "десятитысячн"][digits.len().min(4) - 1];
    let ending = match (case, one(part)) {
        (Case::Nominative, true) => "ая",
        (_, true) => "ой",
        _ => "ых",
    };
    format!(
        "{} {whole_word} {} {denominator}{ending}",
        cardinal(whole, Gender::Feminine, case),
        cardinal(part, Gender::Feminine, case)
    )
}
