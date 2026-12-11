//! Latin words inside Russian text, written in Cyrillic so a Russian voice
//! can say them: known names as Russians say them («YouTube» «ютуб»),
//! abbreviations letter by letter («BBC» «би-би-си»), other words by
//! English spelling rules («Daft Punk» «дафт панк»).
//!
//! Russian voices know only Russian sounds: espeak-ng switched to English
//! phonemes the Russian Piper voices were never trained on, and Vosk voices
//! cannot read Latin letters at all. No maintained Rust crate does English
//! to Russian practical transcription, so the rules below are a small
//! approximation; the table holds the words they get wrong.

/// Names and words read differently from their spelling, lower case.
const KNOWN: &[(&str, &str)] = &[
    ("youtube", "ютуб"),
    ("google", "гугл"),
    ("spotify", "спотифай"),
    ("apple", "эпл"),
    ("iphone", "айфон"),
    ("ipad", "айпад"),
    ("android", "андроид"),
    ("windows", "виндоус"),
    ("microsoft", "майкрософт"),
    ("telegram", "телеграм"),
    ("whatsapp", "вотсап"),
    ("discord", "дискорд"),
    ("twitch", "твич"),
    ("netflix", "нетфликс"),
    ("facebook", "фейсбук"),
    ("instagram", "инстаграм"),
    ("twitter", "твиттер"),
    ("tiktok", "тикток"),
    ("wi-fi", "вай-фай"),
    ("wifi", "вай-фай"),
    ("bluetooth", "блютус"),
    ("email", "имейл"),
    ("e-mail", "имейл"),
    ("ok", "окей"),
    ("okay", "окей"),
    ("linux", "линукс"),
    ("github", "гитхаб"),
    ("chatgpt", "чат джи-пи-ти"),
    ("openai", "оупен эй-ай"),
    ("yandex", "яндекс"),
    ("sintra", "синтра"),
    ("steam", "стим"),
    ("playstation", "плейстейшн"),
    ("xbox", "иксбокс"),
    ("zoom", "зум"),
    ("skype", "скайп"),
    ("amazon", "амазон"),
    ("nvidia", "энвидиа"),
    ("samsung", "самсунг"),
    ("xiaomi", "сяоми"),
    ("huawei", "хуавей"),
    ("python", "пайтон"),
    ("javascript", "джаваскрипт"),
    ("soundcloud", "саундклауд"),
    ("the", "зе"),
    ("and", "энд"),
    ("of", "оф"),
    ("love", "лав"),
    ("you", "ю"),
    ("one", "уан"),
    ("hello", "хэллоу"),
    ("music", "мьюзик"),
    ("nasa", "наса"),
    ("queen", "квин"),
];

const LETTERS: [&str; 26] = [
    "эй",
    "би",
    "си",
    "ди",
    "и",
    "эф",
    "джи",
    "эйч",
    "ай",
    "джей",
    "кей",
    "эл",
    "эм",
    "эн",
    "оу",
    "пи",
    "кью",
    "ар",
    "эс",
    "ти",
    "ю",
    "ви",
    "дабл-ю",
    "экс",
    "уай",
    "зед",
];

/// Letter groups and their sounds, longest first; `^` marks the start of a
/// word.
const GROUPS: &[(&str, &str)] = &[
    ("tion", "шн"),
    ("sion", "жн"),
    ("igh", "ай"),
    ("sch", "ск"),
    ("^kn", "н"),
    ("^wr", "р"),
    ("^wh", "у"),
    ("^y", "й"),
    ("^w", "у"),
    ("^e", "э"),
    ("sh", "ш"),
    ("ch", "ч"),
    ("ph", "ф"),
    ("th", "т"),
    ("ck", "к"),
    ("qu", "кв"),
    ("oo", "у"),
    ("ee", "и"),
    ("ea", "и"),
    ("ai", "ей"),
    ("ay", "ей"),
    ("oa", "оу"),
    ("ou", "ау"),
    ("ow", "оу"),
    ("au", "о"),
    ("aw", "о"),
    ("oi", "ой"),
    ("oy", "ой"),
    ("ew", "ью"),
    ("ey", "ей"),
    ("x", "кс"),
    ("j", "дж"),
    ("w", "в"),
];

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// A known brand in the prepositional case, after «в» or «на»: «на
/// ютубе», «в гугле». Names that end in a vowel do not decline.
pub fn prepositional(word: &str) -> Option<String> {
    let lower = word.to_lowercase();
    let (_, spoken) = KNOWN.iter().find(|(w, _)| *w == lower)?;
    let hard = spoken.ends_with(|c: char| "бвгджзклмнпрстфхцш".contains(c));
    hard.then(|| format!("{spoken}е"))
}

/// A Latin word in Cyrillic.
pub fn to_cyrillic(word: &str) -> String {
    let lower = word.to_lowercase();
    if let Some((_, spoken)) = KNOWN.iter().find(|(w, _)| *w == lower) {
        return (*spoken).to_owned();
    }
    let letters = lower.chars().filter(char::is_ascii_alphabetic).count();
    let capitals = word.chars().filter(char::is_ascii_uppercase).count();
    let vowelless = !lower.chars().any(is_vowel);
    if (capitals == letters && (2..=5).contains(&letters)) || vowelless {
        return spell(&lower);
    }
    transcribe(&lower)
}

/// «bbc» as «би-би-си».
fn spell(word: &str) -> String {
    word.chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| LETTERS[(c as u8 - b'a') as usize])
        .collect::<Vec<_>>()
        .join("-")
}

/// English spelling read by rules: magic «e», closed «u», double letters.
fn transcribe(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    'next: while i < chars.len() {
        let rest: String = chars[i..].iter().collect();
        for (group, sound) in GROUPS {
            let (anchored, group) = match group.strip_prefix('^') {
                Some(g) => (true, g),
                None => (false, *group),
            };
            if (!anchored || i == 0) && rest.starts_with(group) {
                out.push_str(sound);
                i += group.chars().count();
                continue 'next;
            }
        }
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        let after = chars.get(i + 2).copied();
        // A doubled consonant sounds once.
        if next == Some(c) && !is_vowel(c) {
            i += 1;
            continue;
        }
        // Magic «e»: vowel, one consonant, final «e» («game», «time»).
        let magic =
            next.is_some_and(|n| !is_vowel(n)) && after == Some('e') && i + 3 == chars.len();
        out.push_str(match c {
            'a' if magic => "ей",
            'i' if magic => "ай",
            'o' if magic => "оу",
            'u' if magic => "ю",
            'e' if i + 1 == chars.len() && i > 2 => "",
            'a' => "а",
            'e' => "е",
            'i' => "и",
            'o' => "о",
            'u' if next.is_some_and(|n| !is_vowel(n)) => "а",
            'u' => "у",
            'y' => "и",
            'b' => "б",
            'c' if next.is_some_and(|n| matches!(n, 'e' | 'i' | 'y')) => "с",
            'c' | 'k' | 'q' => "к",
            'd' => "д",
            'f' => "ф",
            'g' => "г",
            'h' if i == 0 => "х",
            'h' => "",
            'l' => "л",
            'm' => "м",
            'n' => "н",
            'p' => "п",
            'r' => "р",
            's' => "с",
            't' => "т",
            'v' => "в",
            'z' => "з",
            _ => "",
        });
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::to_cyrillic;

    #[test]
    fn latin_words_read_as_russians_say_them() {
        assert_eq!(to_cyrillic("YouTube"), "ютуб");
        assert_eq!(to_cyrillic("BBC"), "би-би-си");
        assert_eq!(to_cyrillic("Daft"), "дафт");
        assert_eq!(to_cyrillic("Punk"), "панк");
        assert_eq!(to_cyrillic("Netflix"), "нетфликс");
        assert_eq!(to_cyrillic("game"), "гейм");
    }
}
