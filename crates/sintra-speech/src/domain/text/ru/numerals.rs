//! Russian numerals in words, in any case and gender.
//!
//! No maintained Rust crate declines numerals by case (`chislo` and
//! `russian_numbers` write the nominative only), and speech needs the
//! oblique cases: «до пяти градусов», «к трём часам», «в двух минутах».

use super::nouns::{BILLION, MILLION, Noun, THOUSAND};

/// Grammatical gender of what is counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    /// «один час».
    Masculine,
    /// «одна минута».
    Feminine,
    /// «одно окно».
    Neuter,
}

/// Grammatical case. The accusative of inanimate nouns equals the
/// nominative, which is all speech needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// «пять».
    Nominative,
    /// «пяти».
    Genitive,
    /// «пяти» after «к».
    Dative,
    /// «пятью».
    Instrumental,
    /// «пяти» after «о».
    Prepositional,
}

impl Case {
    fn index(self) -> usize {
        match self {
            Self::Nominative => 0,
            Self::Genitive => 1,
            Self::Dative => 2,
            Self::Instrumental => 3,
            Self::Prepositional => 4,
        }
    }
}

/// 0-19 in each case (nominative, genitive, dative, instrumental,
/// prepositional); 1 and 2 are masculine here.
const SMALL: [[&str; 5]; 20] = [
    ["ноль", "ноля", "нолю", "нолём", "ноле"],
    ["один", "одного", "одному", "одним", "одном"],
    ["два", "двух", "двум", "двумя", "двух"],
    ["три", "трёх", "трём", "тремя", "трёх"],
    ["четыре", "четырёх", "четырём", "четырьмя", "четырёх"],
    ["пять", "пяти", "пяти", "пятью", "пяти"],
    ["шесть", "шести", "шести", "шестью", "шести"],
    ["семь", "семи", "семи", "семью", "семи"],
    ["восемь", "восьми", "восьми", "восемью", "восьми"],
    ["девять", "девяти", "девяти", "девятью", "девяти"],
    ["десять", "десяти", "десяти", "десятью", "десяти"],
    [
        "одиннадцать",
        "одиннадцати",
        "одиннадцати",
        "одиннадцатью",
        "одиннадцати",
    ],
    [
        "двенадцать",
        "двенадцати",
        "двенадцати",
        "двенадцатью",
        "двенадцати",
    ],
    [
        "тринадцать",
        "тринадцати",
        "тринадцати",
        "тринадцатью",
        "тринадцати",
    ],
    [
        "четырнадцать",
        "четырнадцати",
        "четырнадцати",
        "четырнадцатью",
        "четырнадцати",
    ],
    [
        "пятнадцать",
        "пятнадцати",
        "пятнадцати",
        "пятнадцатью",
        "пятнадцати",
    ],
    [
        "шестнадцать",
        "шестнадцати",
        "шестнадцати",
        "шестнадцатью",
        "шестнадцати",
    ],
    [
        "семнадцать",
        "семнадцати",
        "семнадцати",
        "семнадцатью",
        "семнадцати",
    ],
    [
        "восемнадцать",
        "восемнадцати",
        "восемнадцати",
        "восемнадцатью",
        "восемнадцати",
    ],
    [
        "девятнадцать",
        "девятнадцати",
        "девятнадцати",
        "девятнадцатью",
        "девятнадцати",
    ],
];

const TENS: [[&str; 5]; 8] = [
    ["двадцать", "двадцати", "двадцати", "двадцатью", "двадцати"],
    ["тридцать", "тридцати", "тридцати", "тридцатью", "тридцати"],
    ["сорок", "сорока", "сорока", "сорока", "сорока"],
    [
        "пятьдесят",
        "пятидесяти",
        "пятидесяти",
        "пятьюдесятью",
        "пятидесяти",
    ],
    [
        "шестьдесят",
        "шестидесяти",
        "шестидесяти",
        "шестьюдесятью",
        "шестидесяти",
    ],
    [
        "семьдесят",
        "семидесяти",
        "семидесяти",
        "семьюдесятью",
        "семидесяти",
    ],
    [
        "восемьдесят",
        "восьмидесяти",
        "восьмидесяти",
        "восемьюдесятью",
        "восьмидесяти",
    ],
    [
        "девяносто",
        "девяноста",
        "девяноста",
        "девяноста",
        "девяноста",
    ],
];

const HUNDREDS: [[&str; 5]; 9] = [
    ["сто", "ста", "ста", "ста", "ста"],
    ["двести", "двухсот", "двумстам", "двумястами", "двухстах"],
    ["триста", "трёхсот", "трёмстам", "тремястами", "трёхстах"],
    [
        "четыреста",
        "четырёхсот",
        "четырёмстам",
        "четырьмястами",
        "четырёхстах",
    ],
    ["пятьсот", "пятисот", "пятистам", "пятьюстами", "пятистах"],
    [
        "шестьсот",
        "шестисот",
        "шестистам",
        "шестьюстами",
        "шестистах",
    ],
    ["семьсот", "семисот", "семистам", "семьюстами", "семистах"],
    [
        "восемьсот",
        "восьмисот",
        "восьмистам",
        "восемьюстами",
        "восьмистах",
    ],
    [
        "девятьсот",
        "девятисот",
        "девятистам",
        "девятьюстами",
        "девятистах",
    ],
];

/// Feminine and neuter forms of «один» and «два» where they differ.
fn gendered(n: u64, gender: Gender, case: Case) -> Option<&'static str> {
    use Case::*;
    Some(match (n, gender, case) {
        (1, Gender::Feminine, Nominative) => "одна",
        (1, Gender::Feminine, _) => "одной",
        (1, Gender::Neuter, Nominative) => "одно",
        (2, Gender::Feminine, Nominative) => "две",
        _ => return None,
    })
}

/// Scale words, largest first.
const SCALES: [(u64, &Noun); 3] = [
    (1_000_000_000, &BILLION),
    (1_000_000, &MILLION),
    (1_000, &THOUSAND),
];

/// Which of the three counting forms a number takes in the nominative:
/// 0 for «один час», 1 for «два часа», 2 for «пять часов».
pub fn plural_form(n: u64) -> usize {
    let (last, tens) = (n % 10, n % 100);
    if (11..=14).contains(&tens) {
        2
    } else if last == 1 {
        0
    } else if (2..=4).contains(&last) {
        1
    } else {
        2
    }
}

/// `n` and the noun it counts: «две минуты», «до пяти градусов».
pub fn counted(n: u64, noun: &Noun, case: Case) -> String {
    format!("{} {}", cardinal(n, noun.gender, case), noun.form(n, case))
}

/// `n` in words, agreeing with `gender` and declined for `case`.
pub fn cardinal(n: u64, gender: Gender, case: Case) -> String {
    if n == 0 {
        return SMALL[0][case.index()].to_owned();
    }
    let mut words = Vec::new();
    let mut rest = n;
    for (value, scale) in SCALES {
        let count = rest / value;
        if count == 0 {
            continue;
        }
        rest %= value;
        let count = count % 1000;
        // «тысяча двести», not «одна тысяча двести», as people say it.
        if count != 1 {
            below_thousand(count, scale.gender, case, &mut words);
        }
        words.push(scale.form(count, case));
    }
    below_thousand(rest, gender, case, &mut words);
    words.join(" ")
}

fn below_thousand(n: u64, gender: Gender, case: Case, words: &mut Vec<&'static str>) {
    let c = case.index();
    if n >= 100 {
        words.push(HUNDREDS[(n / 100 - 1) as usize][c]);
    }
    let rest = n % 100;
    if rest >= 20 {
        words.push(TENS[(rest / 10 - 2) as usize][c]);
        if !rest.is_multiple_of(10) {
            words.push(unit(rest % 10, gender, case));
        }
    } else if rest > 0 {
        words.push(unit(rest, gender, case));
    }
}

fn unit(n: u64, gender: Gender, case: Case) -> &'static str {
    gendered(n, gender, case).unwrap_or(SMALL[n as usize][case.index()])
}
