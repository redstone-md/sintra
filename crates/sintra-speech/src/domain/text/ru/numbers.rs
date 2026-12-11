//! Numbers written with digits, read as words with what follows them:
//! units, currencies, percent, ordinals, dates, times and years.

use super::amounts::{decimal, money, sentence_ends, with_unit};
use super::dates::{self, month_at};
use super::nouns::{DOLLAR, EURO, Noun, RUBLE, unit_at};
use super::numerals::{Case, Gender, cardinal};
use super::ordinals::ordinal;
use regex::Regex;
use std::sync::LazyLock;

/// A number with its sign, digit groups, decimal part or the dots and colon
/// of a date or time.
static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[+\-−]?(?:\d{1,3}(?:[ \u{00A0}\u{202F}]\d{3})+|\d+)(?:[.,:]\d+)*").expect("valid")
});
/// An ordinal ending after a hyphen: «5-й», «2-го», «1-я».
static ORDINAL_SUFFIX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^-?(ого|ому|ыми|ых|ым|ом|ой|ый|ий|ая|ое|ую|го|му|ми|й|я|е|ю|х|м)\b")
        .expect("valid")
});
/// «год», «года», «году» or «г.» after a year.
static YEAR_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(годы|годах|году|года|год|гг\.|г\.)").expect("valid"));
/// The first day of a range before its month: «с 1 по 5 мая».
static DAY_RANGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:по|до|и|[-–—])\s*\d{1,2}\s+").expect("valid"));
/// Currency signs written before the amount: «$14», «€5».
const PREFIX_CURRENCIES: [(char, &Noun); 4] = [
    ('$', &DOLLAR),
    ('€', &EURO),
    ('₽', &RUBLE),
    ('£', &super::nouns::POUND),
];

/// The case a preposition gives the number after it, when it changes it.
/// «в» and «на» take the accusative, which equals the nominative here.
pub fn preposition_case(word: &str) -> Option<Case> {
    Some(match word {
        "до" | "от" | "около" | "более" | "менее" | "больше" | "меньше" | "свыше" | "из"
        | "без" | "после" | "для" | "кроме" | "у" | "против" | "вместо" | "среди" | "с" | "со"
        | "выше" | "ниже" | "возле" | "порядка" => Case::Genitive,
        "к" | "ко" | "согласно" | "благодаря" => Case::Dative,
        "между" | "над" | "под" | "перед" => Case::Instrumental,
        "о" | "об" | "при" => Case::Prepositional,
        _ => return None,
    })
}

/// Rewrites every number in `text` as words.
pub fn expand(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let mut rest = text;
    while let Some(found) = NUMBER.find(rest) {
        let mut before = &rest[..found.start()];
        let mut written = found.as_str();
        // A hyphen after a letter is a hyphen, not a minus («COVID-19»).
        if written.starts_with('-') && before.ends_with(char::is_alphanumeric) {
            before = &rest[..found.start() + 1];
            written = &written[1..];
        }
        let prefix = PREFIX_CURRENCIES
            .iter()
            .find(|(sign, _)| before.trim_end().ends_with(*sign));
        if let Some((sign, _)) = prefix {
            before = &before[..before.trim_end().len() - sign.len_utf8()];
        }
        out.push_str(before);
        let after = &rest[found.end()..];
        let previous = last_word(&out);
        let reading = Reader {
            previous: &previous,
            case: preposition_case(&previous),
            prefix: prefix.map(|(_, noun)| *noun),
        }
        .read(written, after);
        out.push_str(&reading.words);
        rest = &after[reading.consumed..];
    }
    out.push_str(rest);
    out
}

/// The last word of `text`, lower case.
fn last_word(text: &str) -> String {
    text.split(|c: char| !c.is_alphabetic())
        .rfind(|w| !w.is_empty())
        .unwrap_or("")
        .to_lowercase()
}

/// What a number became and how much of the text after it was used.
struct Reading {
    words: String,
    consumed: usize,
}

struct Reader<'a> {
    previous: &'a str,
    case: Option<Case>,
    prefix: Option<&'static Noun>,
}

impl Reader<'_> {
    fn read(&self, written: &str, after: &str) -> Reading {
        let (sign, digits) = split_sign(written);
        let reading = self
            .time_or_date(digits)
            .unwrap_or_else(|| self.amount(digits, after));
        let words = match (sign, reading.words.is_empty()) {
            (Some(sign), false) => format!("{sign} {}", reading.words),
            _ => reading.words,
        };
        Reading { words, ..reading }
    }

    fn case(&self) -> Case {
        self.case.unwrap_or(Case::Nominative)
    }

    fn time_or_date(&self, digits: &str) -> Option<Reading> {
        let parts: Vec<&str> = digits.split(['.', ':']).collect();
        let numbers: Vec<u64> = parts.iter().filter_map(|p| p.parse().ok()).collect();
        let case = dates::day_case(self.previous, self.case);
        let words = match (numbers.as_slice(), digits.contains(':')) {
            ([h, m], true) if *h < 24 && *m < 60 && parts[1].len() == 2 => {
                dates::time(*h, *m, self.case())
            }
            ([d, m, y], false) => dates::numeric_date(*d, *m, Some(*y), case)?,
            _ => return None,
        };
        Some(Reading { words, consumed: 0 })
    }

    fn amount(&self, digits: &str, after: &str) -> Reading {
        let clean: String = digits.chars().filter(char::is_ascii_digit).collect();
        let (whole, fraction) = match digits.rfind([',', '.']) {
            Some(i) => (
                digits[..i]
                    .chars()
                    .filter(char::is_ascii_digit)
                    .collect::<String>(),
                Some(&digits[i + 1..]),
            ),
            None => (clean, None),
        };
        let Ok(value) = whole.parse::<u64>() else {
            // Too long for a number: read digit by digit.
            let words = digits
                .chars()
                .filter_map(|c| c.to_digit(10))
                .map(|d| cardinal(u64::from(d), Gender::Masculine, Case::Nominative))
                .collect::<Vec<_>>()
                .join(" ");
            return Reading { words, consumed: 0 };
        };
        if let Some(noun) = self.prefix {
            return Reading {
                words: money(value, fraction, noun, self.case()),
                consumed: 0,
            };
        }
        if fraction.is_none()
            && let Some(reading) = self.with_word_after(value, after)
        {
            return reading;
        }
        let spaced = after.strip_prefix([' ', '\u{00A0}']).unwrap_or(after);
        if let Some((unit, length, dot)) = unit_at(spaced) {
            let consumed = after.len() - spaced.len() + length;
            return Reading {
                words: with_unit(
                    value,
                    fraction,
                    unit,
                    self.case(),
                    dot && sentence_ends(&spaced[length..]),
                ),
                consumed,
            };
        }
        let gender = gender_of(next_word(after), value);
        let words = match fraction {
            Some(fraction) => decimal(value, fraction, self.case()),
            None => cardinal(value, gender, self.case()),
        };
        Reading { words, consumed: 0 }
    }

    /// Ordinal endings, a month or a year word after the number.
    fn with_word_after(&self, value: u64, after: &str) -> Option<Reading> {
        if let Some(found) = ORDINAL_SUFFIX.captures(after) {
            let (gender, case) = suffix_grammar(&found[1]);
            let consumed = found.get(0)?.end();
            return Some(Reading {
                words: ordinal(value, gender, case),
                consumed,
            });
        }
        let spaced = after.trim_start();
        if let Some((month, length)) = month_at(spaced).filter(|_| (1..=31).contains(&value)) {
            let case = dates::day_case(self.previous, self.case);
            let consumed = after.len() - spaced.len() + length;
            return Some(Reading {
                words: dates::day_and_month(value, month, case),
                consumed,
            });
        }
        let range = DAY_RANGE.find(after).filter(|_| (1..=31).contains(&value));
        if range.is_some_and(|r| month_at(&after[r.end()..]).is_some()) {
            let case = dates::day_case(self.previous, self.case);
            let words = ordinal(value, Gender::Neuter, case);
            return Some(Reading { words, consumed: 0 });
        }
        let found = YEAR_WORD
            .captures(after)
            .filter(|_| (1000..=2999).contains(&value))?;
        let written = &found[1];
        let case = match written {
            "года" => Case::Genitive,
            "году" if self.case == Some(Case::Dative) => Case::Dative,
            "году" => Case::Prepositional,
            "год" => Case::Nominative,
            _ => dates::year_case(self.previous, self.case),
        };
        let consumed = found.get(0)?.end();
        let mut words = dates::year(value, case);
        if written.ends_with('.') && sentence_ends(&after[consumed..]) {
            words.push('.');
        }
        Some(Reading { words, consumed })
    }
}

fn split_sign(written: &str) -> (Option<&'static str>, &str) {
    match written.chars().next() {
        Some('+') => (Some("плюс"), &written[1..]),
        Some('-') => (Some("минус"), &written[1..]),
        Some('−') => (Some("минус"), &written['−'.len_utf8()..]),
        _ => (None, written),
    }
}

/// Grammar of an ordinal ending: «-й» masculine nominative, «-го»
/// genitive, «-я» feminine.
fn suffix_grammar(suffix: &str) -> (Gender, Case) {
    match suffix {
        "я" | "ая" => (Gender::Feminine, Case::Nominative),
        "ю" | "ую" => (Gender::Feminine, Case::Nominative),
        "е" | "ое" => (Gender::Neuter, Case::Nominative),
        "го" | "ого" | "х" | "ых" => (Gender::Masculine, Case::Genitive),
        "му" | "ому" => (Gender::Masculine, Case::Dative),
        "м" | "ым" | "ми" | "ыми" => (Gender::Masculine, Case::Instrumental),
        "ом" => (Gender::Masculine, Case::Prepositional),
        "ой" => (Gender::Feminine, Case::Genitive),
        _ => (Gender::Masculine, Case::Nominative),
    }
}

/// The word after a number.
fn next_word(after: &str) -> &str {
    after
        .trim_start()
        .split(|c: char| !c.is_alphabetic())
        .next()
        .unwrap_or("")
}

/// Gender guessed from the noun after `value`, which only «один» and «два»
/// show: after one the noun is nominative («одна минута», «одно окно»),
/// after two genitive («две минуты», «два стола»).
fn gender_of(noun: &str, value: u64) -> Gender {
    let lower = noun.to_lowercase();
    let one = value % 10 == 1 && value % 100 != 11;
    if one && lower.ends_with(['а', 'я']) || !one && lower.ends_with(['ы', 'и']) {
        Gender::Feminine
    } else if one && lower.ends_with(['о', 'е']) {
        Gender::Neuter
    } else {
        Gender::Masculine
    }
}
