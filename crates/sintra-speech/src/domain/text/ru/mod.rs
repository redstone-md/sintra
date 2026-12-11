//! Russian text read the way a person reads it aloud: numbers, dates,
//! units, money, abbreviations, acronyms and Latin words become Cyrillic
//! words in the right case.

mod amounts;
mod dates;
mod latin;
mod nouns;
mod numbers;
mod numerals;
mod ordinals;
mod words;

/// Rewrites `text` with every number and abbreviation as words.
pub fn normalize(text: &str) -> String {
    words::expand(&numbers::expand(text))
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn numbers_dates_units_and_brands_are_read_as_words() {
        let cases = [
            (
                "Встреча 3 марта в 14:30.",
                "Встреча третьего марта в четырнадцать тридцать.",
            ),
            ("С 1 по 5 мая.", "С первого по пятое мая."),
            (
                "Стоит 1 250 ₽, т.е. дорого.",
                "Стоит тысяча двести пятьдесят рублей, то есть дорого.",
            ),
            (
                "За $14 и 2,5 кг.",
                "За четырнадцать долларов и две целых пять десятых килограмма.",
            ),
            (
                "На улице +5°C, ветер 3 м/с.",
                "На улице плюс пять градусов, ветер три метра в секунду.",
            ),
            (
                "В 2026 году скидка 15%.",
                "В две тысячи двадцать шестом году скидка пятнадцать процентов.",
            ),
            (
                "Это 21-й век и 2 минуты.",
                "Это двадцать первый век и две минуты.",
            ),
            ("Включи YouTube и BBC.", "Включи ютуб и би-би-си."),
            ("Найди на YouTube.", "Найди на ютубе."),
        ];
        for (written, spoken) in cases {
            assert_eq!(normalize(written), spoken, "{written}");
        }
    }
}
