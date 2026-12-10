//! Phrases that change Sintra's own voice: «смени голос на Ирину», «говори
//! мужским голосом», «говори быстрее», "switch to the male voice", "speak
//! slower". Checked before the music grammar, which would otherwise read
//! «включи женский голос» as a song request, so a phrase qualifies only with
//! a verb and either a voice word with a name or gender, or a speed word.

use crate::domain::voice_choice::{VoiceChange, VoiceWish};
use sintra_speech_protocol::catalog;

/// Verbs that start a request about how to speak.
const VERBS: &[&str] = &[
    "смени",
    "сменить",
    "поменяй",
    "поменять",
    "переключи",
    "переключись",
    "включи",
    "поставь",
    "сделай",
    "давай",
    "говори",
    "говорить",
    "разговаривай",
    "используй",
    "выбери",
    "switch",
    "change",
    "use",
    "set",
    "speak",
    "talk",
    "pick",
    "select",
    "make",
];
/// Words for "voice" in both languages, in any case.
const VOICE: &[&str] = &["голос", "голосом", "голоса", "voice"];
const FEMALE: &[&str] = &[
    "женский",
    "женским",
    "женского",
    "женщины",
    "женщиной",
    "female",
    "woman",
    "woman's",
    "girl",
];
const MALE: &[&str] = &[
    "мужской",
    "мужским",
    "мужского",
    "мужчины",
    "мужчиной",
    "male",
    "man",
    "man's",
    "guy",
];
const FASTER: &[&str] = &["быстрее", "побыстрее", "быстрей", "faster", "quicker"];
const SLOWER: &[&str] = &["медленнее", "помедленнее", "медленней", "slower"];
const NORMAL: &[&str] = &[
    "обычной",
    "обычная",
    "нормальной",
    "нормальная",
    "normal",
    "usual",
];
const SPEED: &[&str] = &[
    "скоростью",
    "скорость",
    "темп",
    "темпом",
    "speed",
    "pace",
    "rate",
];
const RESET: &[&str] = &["стандартный", "обычный", "default", "usual"];

/// Parses addressed, normalized text; `None` when it is not about the voice.
pub fn parse(text: &str) -> Option<VoiceChange> {
    let words: Vec<&str> = text.split(' ').filter(|w| !w.is_empty()).collect();
    let has = |set: &[&str]| words.iter().any(|w| set.contains(w));
    if !has(VERBS) {
        return None;
    }
    if has(VOICE) {
        return wish(&words).or_else(|| has(RESET).then_some(VoiceChange::Reset));
    }
    let speaking = has(&["говори", "говорить", "разговаривай", "speak", "talk"]);
    if speaking && has(FASTER) {
        return Some(VoiceChange::Faster);
    }
    if speaking && has(SLOWER) {
        return Some(VoiceChange::Slower);
    }
    (speaking && has(NORMAL) && has(SPEED)).then_some(VoiceChange::NormalSpeed)
}

/// The voice a phrase names: a speaker by one or two words, else a gender.
fn wish(words: &[&str]) -> Option<VoiceChange> {
    let named = words
        .windows(2)
        .map(|pair| pair.join(" "))
        .chain(words.iter().map(|w| w.trim_end_matches("'s").to_string()))
        .find_map(|candidate| catalog::voice_named(&candidate, None));
    if let Some(spec) = named {
        return Some(VoiceChange::Use(VoiceWish::Named(spec.name.into())));
    }
    if words.iter().any(|w| FEMALE.contains(w)) {
        return Some(VoiceChange::Use(VoiceWish::Female));
    }
    words
        .iter()
        .any(|w| MALE.contains(w))
        .then_some(VoiceChange::Use(VoiceWish::Male))
}

#[cfg(test)]
mod tests {
    use super::parse;
    use crate::domain::normalize::normalize;
    use crate::domain::voice_choice::{VoiceChange, VoiceWish};

    fn voice(text: &str) -> Option<VoiceChange> {
        parse(&normalize(text))
    }

    fn named(name: &str) -> Option<VoiceChange> {
        Some(VoiceChange::Use(VoiceWish::Named(name.into())))
    }

    #[test]
    fn voice_and_speed_requests_in_both_languages() {
        assert_eq!(voice("Смени голос на Ирину"), named("piper-ru-irina"));
        assert_eq!(voice("говори голосом Дениса"), named("piper-ru-denis"));
        assert_eq!(voice("use Amy's voice"), named("piper-en-amy"));
        assert_eq!(voice("switch to the voice of John"), named("piper-en-john"));
        assert_eq!(
            voice("говори мужским голосом"),
            Some(VoiceChange::Use(VoiceWish::Male))
        );
        assert_eq!(
            voice("switch to the female voice"),
            Some(VoiceChange::Use(VoiceWish::Female))
        );
        assert_eq!(voice("говори побыстрее"), Some(VoiceChange::Faster));
        assert_eq!(voice("speak slower please"), Some(VoiceChange::Slower));
        assert_eq!(
            voice("говори с обычной скоростью"),
            Some(VoiceChange::NormalSpeed)
        );
        assert_eq!(
            voice("верни стандартный голос"),
            None,
            "no verb from the list"
        );
        assert_eq!(voice("поставь стандартный голос"), Some(VoiceChange::Reset));
    }

    #[test]
    fn music_and_questions_are_left_alone() {
        assert_eq!(voice("включи голос улиц"), None);
        assert_eq!(voice("включи джаз"), None);
        assert_eq!(voice("play the voice"), None);
        assert_eq!(voice("какой у тебя голос"), None);
        assert_eq!(voice("play faster than light"), None);
    }
}
