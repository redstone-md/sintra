//! Counted nouns: units, currencies and scale words, with the forms a
//! number asks for («1 минута», «2 минуты», «5 минут», «до 5 минут»).

use super::numerals::{Case, Gender, plural_form};

/// A noun that follows a number.
pub struct Noun {
    /// Its gender, which «один» and «два» agree with.
    pub gender: Gender,
    /// Nominative after one, two to four, five or more.
    nominative: [&'static str; 3],
    /// Genitive, dative, instrumental and prepositional plural.
    plural: [&'static str; 4],
    /// The same cases in the singular, after numbers ending in one.
    singular: [&'static str; 4],
}

impl Noun {
    /// The form after `count` in `case`.
    pub fn form(&self, count: u64, case: Case) -> &'static str {
        let one = count % 10 == 1 && count % 100 != 11;
        match case {
            Case::Nominative => self.nominative[plural_form(count)],
            Case::Genitive => self.oblique(one, 0),
            Case::Dative => self.oblique(one, 1),
            Case::Instrumental => self.oblique(one, 2),
            Case::Prepositional => self.oblique(one, 3),
        }
    }

    /// The genitive singular, read after a fraction («2,5 процента»).
    pub fn genitive_singular(&self) -> &'static str {
        self.singular[0]
    }

    fn oblique(&self, one: bool, i: usize) -> &'static str {
        if one {
            self.singular[i]
        } else {
            self.plural[i]
        }
    }
}

/// Forms in the order of [`Noun`]: gender, the three nominatives, the
/// plural oblique cases from the genitive, the singular ones.
macro_rules! noun {
    ($g:ident, [$a:expr, $b:expr, $c:expr], [$d:expr, $e:expr, $f:expr, $h:expr], [$i:expr, $j:expr, $k:expr, $l:expr]) => {
        Noun {
            gender: Gender::$g,
            nominative: [$a, $b, $c],
            plural: [$d, $e, $f, $h],
            singular: [$i, $j, $k, $l],
        }
    };
}

/// Hard-stem masculine nouns decline alike: «метр», «метра», «метров».
macro_rules! hard {
    ($s:literal) => {
        noun!(
            Masculine,
            [$s, concat!($s, "а"), concat!($s, "ов")],
            [
                concat!($s, "ов"),
                concat!($s, "ам"),
                concat!($s, "ами"),
                concat!($s, "ах")
            ],
            [
                concat!($s, "а"),
                concat!($s, "у"),
                concat!($s, "ом"),
                concat!($s, "е")
            ]
        )
    };
}

/// Feminine nouns in «-а» with a hard stem: «минута», «минуты», «минут».
macro_rules! feminine {
    ($s:literal) => {
        noun!(
            Feminine,
            [concat!($s, "а"), concat!($s, "ы"), $s],
            [$s, concat!($s, "ам"), concat!($s, "ами"), concat!($s, "ах")],
            [
                concat!($s, "ы"),
                concat!($s, "е"),
                concat!($s, "ой"),
                concat!($s, "е")
            ]
        )
    };
}

pub const THOUSAND: Noun = noun!(
    Feminine,
    ["тысяча", "тысячи", "тысяч"],
    ["тысяч", "тысячам", "тысячами", "тысячах"],
    ["тысячи", "тысяче", "тысячей", "тысяче"]
);
pub const MILLION: Noun = hard!("миллион");
pub const BILLION: Noun = hard!("миллиард");

pub const DEGREE: Noun = hard!("градус");
pub const PERCENT: Noun = hard!("процент");
pub const RUBLE: Noun = noun!(
    Masculine,
    ["рубль", "рубля", "рублей"],
    ["рублей", "рублям", "рублями", "рублях"],
    ["рубля", "рублю", "рублём", "рубле"]
);
pub const KOPECK: Noun = noun!(
    Feminine,
    ["копейка", "копейки", "копеек"],
    ["копеек", "копейкам", "копейками", "копейках"],
    ["копейки", "копейке", "копейкой", "копейке"]
);
pub const DOLLAR: Noun = hard!("доллар");
pub const CENT: Noun = hard!("цент");
pub const EURO: Noun = noun!(
    Neuter,
    ["евро", "евро", "евро"],
    ["евро", "евро", "евро", "евро"],
    ["евро", "евро", "евро", "евро"]
);
pub const POUND: Noun = hard!("фунт");
pub const YUAN: Noun = noun!(
    Masculine,
    ["юань", "юаня", "юаней"],
    ["юаней", "юаням", "юанями", "юанях"],
    ["юаня", "юаню", "юанем", "юане"]
);
pub const HOUR: Noun = hard!("час");
pub const MINUTE: Noun = feminine!("минут");
pub const SECOND: Noun = feminine!("секунд");
pub const MILLISECOND: Noun = feminine!("миллисекунд");
pub const KILOMETRE: Noun = hard!("километр");
pub const METRE: Noun = hard!("метр");
pub const CENTIMETRE: Noun = hard!("сантиметр");
pub const MILLIMETRE: Noun = hard!("миллиметр");
pub const KILOGRAM: Noun = hard!("килограмм");
pub const GRAM: Noun = hard!("грамм");
pub const LITRE: Noun = hard!("литр");
pub const MILLILITRE: Noun = hard!("миллилитр");
pub const GIGABYTE: Noun = hard!("гигабайт");
pub const MEGABYTE: Noun = hard!("мегабайт");
pub const KILOBYTE: Noun = hard!("килобайт");
pub const TERABYTE: Noun = hard!("терабайт");
pub const HERTZ: Noun = noun!(
    Masculine,
    ["герц", "герца", "герц"],
    ["герц", "герцам", "герцами", "герцах"],
    ["герца", "герцу", "герцем", "герце"]
);
pub const KILOHERTZ: Noun = noun!(
    Masculine,
    ["килогерц", "килогерца", "килогерц"],
    ["килогерц", "килогерцам", "килогерцами", "килогерцах"],
    ["килогерца", "килогерцу", "килогерцем", "килогерце"]
);
pub const MEGAHERTZ: Noun = noun!(
    Masculine,
    ["мегагерц", "мегагерца", "мегагерц"],
    ["мегагерц", "мегагерцам", "мегагерцами", "мегагерцах"],
    ["мегагерца", "мегагерцу", "мегагерцем", "мегагерце"]
);
pub const GIGAHERTZ: Noun = noun!(
    Masculine,
    ["гигагерц", "гигагерца", "гигагерц"],
    ["гигагерц", "гигагерцам", "гигагерцами", "гигагерцах"],
    ["гигагерца", "гигагерцу", "гигагерцем", "гигагерце"]
);
pub const WATT: Noun = noun!(
    Masculine,
    ["ватт", "ватта", "ватт"],
    ["ватт", "ваттам", "ваттами", "ваттах"],
    ["ватта", "ватту", "ваттом", "ватте"]
);
pub const KILOWATT: Noun = noun!(
    Masculine,
    ["киловатт", "киловатта", "киловатт"],
    ["киловатт", "киловаттам", "киловаттами", "киловаттах"],
    ["киловатта", "киловатту", "киловаттом", "киловатте"]
);

/// A unit written after a number, the noun it reads as, and words that
/// follow the noun («км/ч» is «километров в час»).
pub struct Unit {
    /// How it is written, lower case, without a final dot.
    pub written: &'static str,
    /// The counted noun.
    pub noun: &'static Noun,
    /// Words after the noun, or empty.
    pub tail: &'static str,
}

const fn unit(written: &'static str, noun: &'static Noun, tail: &'static str) -> Unit {
    Unit {
        written,
        noun,
        tail,
    }
}

/// Units after a number, the longest spellings first so «км/ч» wins over
/// «км». Single letters that are also words («в», «с» alone) are left out
/// unless a number makes them clear; «с» after a number reads «секунд».
pub const UNITS: &[Unit] = &[
    unit("км/ч", &KILOMETRE, "в час"),
    unit("м/с", &METRE, "в секунду"),
    unit("руб", &RUBLE, ""),
    unit("коп", &KOPECK, ""),
    unit("тыс", &THOUSAND, ""),
    unit("млн", &MILLION, ""),
    unit("млрд", &BILLION, ""),
    unit("мин", &MINUTE, ""),
    unit("сек", &SECOND, ""),
    unit("мс", &MILLISECOND, ""),
    unit("ч", &HOUR, ""),
    unit("с", &SECOND, ""),
    unit("км", &KILOMETRE, ""),
    unit("см", &CENTIMETRE, ""),
    unit("мм", &MILLIMETRE, ""),
    unit("м", &METRE, ""),
    unit("кг", &KILOGRAM, ""),
    unit("г", &GRAM, ""),
    unit("мл", &MILLILITRE, ""),
    unit("л", &LITRE, ""),
    unit("тб", &TERABYTE, ""),
    unit("гб", &GIGABYTE, ""),
    unit("мб", &MEGABYTE, ""),
    unit("кб", &KILOBYTE, ""),
    unit("ггц", &GIGAHERTZ, ""),
    unit("мгц", &MEGAHERTZ, ""),
    unit("кгц", &KILOHERTZ, ""),
    unit("гц", &HERTZ, ""),
    unit("квт", &KILOWATT, ""),
    unit("вт", &WATT, ""),
    unit("°c", &DEGREE, ""),
    unit("°", &DEGREE, ""),
    unit("%", &PERCENT, ""),
    unit("₽", &RUBLE, ""),
    unit("$", &DOLLAR, ""),
    unit("€", &EURO, ""),
    unit("£", &POUND, ""),
    unit("¥", &YUAN, ""),
    unit("rub", &RUBLE, ""),
    unit("usd", &DOLLAR, ""),
    unit("eur", &EURO, ""),
];

/// The unit written at the start of `text`, matched case-insensitively and
/// ending at a word boundary, its length in bytes and whether a dot ends
/// the abbreviation («руб.»), which then belongs to it.
pub fn unit_at(text: &str) -> Option<(&'static Unit, usize, bool)> {
    let lower = text.to_lowercase();
    UNITS.iter().find_map(|u| {
        let rest = lower.strip_prefix(u.written)?;
        let boundary = rest.chars().next().is_none_or(|c| !c.is_alphanumeric());
        if !boundary {
            return None;
        }
        let dot = rest.starts_with('.') && u.written.chars().all(char::is_alphabetic);
        // Lower-casing keeps byte lengths for these spellings.
        Some((u, u.written.len() + usize::from(dot), dot))
    })
}
