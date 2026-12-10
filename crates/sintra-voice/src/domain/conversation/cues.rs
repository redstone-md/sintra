//! Short phrases that steer the conversation rather than ask something.
//! They are matched whole, on normalized text without the name, so a
//! question that merely contains "поговорим" is still a question.

use crate::domain::normalize::normalize;

/// A phrase about the conversation itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    /// "давай поболтаем", "let's chat": turn chat mode on.
    ChatOn,
    /// "хватит болтать", "stop chatting": turn chat mode off.
    ChatOff,
    /// "пока", "спасибо, всё", "that's all": end the conversation.
    Goodbye,
}

const CHAT_ON: &[&str] = &[
    "давай поболтаем",
    "поболтаем",
    "давай поговорим",
    "поговорим",
    "давай болтать",
    "поболтай со мной",
    "поговори со мной",
    "let's chat",
    "lets chat",
    "let's talk",
    "lets talk",
    "chat with me",
    "talk to me",
];

const CHAT_OFF: &[&str] = &[
    "хватит болтать",
    "хватит болтовни",
    "закончим разговор",
    "конец разговора",
    "stop chatting",
    "enough chatting",
    "end the chat",
];

const GOODBYE: &[&str] = &[
    "пока",
    "хватит",
    "все",
    "спасибо все",
    "все спасибо",
    "спасибо это все",
    "это все",
    "на этом все",
    "до свидания",
    "bye",
    "bye bye",
    "goodbye",
    "that's all",
    "that is all",
    "thanks that's all",
    "thank you that's all",
    "that's it",
];

/// Said while Sintra speaks, these stop it without asking anything new.
const HUSH: &[&str] = &[
    "стоп",
    "хватит",
    "замолчи",
    "помолчи",
    "молчи",
    "тихо",
    "заткнись",
    "достаточно",
    "стоп стоп",
    "stop",
    "stop stop",
    "stop talking",
    "shut up",
    "be quiet",
    "quiet",
    "enough",
    "hush",
];

/// Sounds that answer nobody: back-channel noises and verbal fillers.
/// "да" and "нет" are not here, because Sintra may have asked something.
const FILLER: &[&str] = &[
    "а", "ага", "ах", "блин", "вот", "о", "ой", "ох", "мм", "ммм", "угу", "ну", "хм", "хмм", "э",
    "ээ", "эээ", "эм", "так", "ah", "er", "hm", "hmm", "huh", "mhm", "mm", "oh", "uh", "uh-huh",
    "um", "umm",
];

impl Cue {
    /// The cue a whole phrase is, if any.
    pub fn of(text: &str) -> Option<Self> {
        let text = normalize(text);
        [
            (Self::ChatOn, CHAT_ON),
            (Self::ChatOff, CHAT_OFF),
            (Self::Goodbye, GOODBYE),
        ]
        .into_iter()
        .find(|(_, phrases)| phrases.contains(&text.as_str()))
        .map(|(cue, _)| cue)
    }
}

/// Whether the phrase asks Sintra to stop talking.
pub fn is_hush(text: &str) -> bool {
    HUSH.contains(&normalize(text).as_str())
}

/// Whether a partial transcript holds words, not noise: one non-filler
/// word of three letters or more, or two of two letters or more. The
/// recognizer turns coughs, keyboards and music into "а", "и", "э", so a
/// sound alone never interrupts a reply.
pub fn is_speech(text: &str) -> bool {
    let text = normalize(text);
    let words: Vec<usize> = text
        .split(' ')
        .filter(|word| !word.is_empty() && !FILLER.contains(word))
        .map(|word| word.chars().filter(|c| c.is_alphabetic()).count())
        .filter(|letters| *letters >= 2)
        .collect();
    words.iter().any(|letters| *letters >= 3) || words.len() >= 2
}

/// Whether the phrase is only filler ("ага", "ну блин", "hmm"), which in a
/// follow-up window is chatter between people, not a request.
pub fn is_filler(text: &str) -> bool {
    normalize(text)
        .split(' ')
        .all(|word| word.is_empty() || FILLER.contains(&word))
}

#[cfg(test)]
mod tests {
    use super::is_speech;

    #[test]
    fn noise_turned_into_sounds_is_not_speech_but_words_are() {
        for noise in ["а", "и", "э", "ну", "а и", "хм ага", ""] {
            assert!(!is_speech(noise), "{noise:?}");
        }
        for words in ["подожди", "стоп", "не то", "wait", "no no"] {
            assert!(is_speech(words), "{words:?}");
        }
    }
}
