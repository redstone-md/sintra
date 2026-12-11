//! Spoken recording commands: «Синтра, начни запись», «стоп запись»,
//! «включи последнюю запись», "start recording", "stop recording". Checked
//! before the music grammar, which would read «стоп запись» as a plain
//! stop and «включи запись» as a song request.

use crate::domain::recording::RecordAction;

const START: &[&str] = &[
    "начни запись",
    "начать запись",
    "начинай запись",
    "включи запись",
    "запусти запись",
    "старт запись",
    "запиши разговор",
    "записывай разговор",
    "записывай",
    "start recording",
    "start the recording",
    "record this",
    "record the conversation",
    "record this conversation",
];
const STOP: &[&str] = &[
    "стоп запись",
    "останови запись",
    "остановить запись",
    "выключи запись",
    "отключи запись",
    "прекрати запись",
    "закончи запись",
    "заверши запись",
    "хватит записывать",
    "перестань записывать",
    "не записывай",
    "stop recording",
    "stop the recording",
    "end the recording",
    "end recording",
    "don't record",
];
const PLAY: &[&str] = &[
    "включи последнюю запись",
    "воспроизведи запись",
    "воспроизведи последнюю запись",
    "проиграй запись",
    "проиграй последнюю запись",
    "play the recording",
    "play the last recording",
    "play back the recording",
];
/// Politeness dropped before matching.
const POLITE: &[&str] = &["пожалуйста", "please", "ка"];

/// The recording command in addressed, normalized text, if any.
pub fn parse(text: &str) -> Option<RecordAction> {
    let words: Vec<&str> = text
        .split(' ')
        .filter(|w| !w.is_empty() && !POLITE.contains(w))
        .collect();
    let phrase = words.join(" ");
    let is = |set: &[&str]| set.contains(&phrase.as_str());
    if is(STOP) {
        Some(RecordAction::Stop)
    } else if is(START) {
        Some(RecordAction::Start)
    } else if is(PLAY) {
        Some(RecordAction::Play {
            recording: None,
            layer: None,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::parse;
    use crate::domain::normalize::normalize;
    use crate::domain::recording::RecordAction;

    fn heard(text: &str) -> Option<RecordAction> {
        parse(&normalize(text))
    }

    #[test]
    fn start_and_stop_in_both_languages() {
        assert_eq!(heard("Начни запись, пожалуйста"), Some(RecordAction::Start));
        assert_eq!(heard("стоп запись"), Some(RecordAction::Stop));
        assert_eq!(heard("Stop recording!"), Some(RecordAction::Stop));
        assert_eq!(heard("start recording please"), Some(RecordAction::Start));
        assert!(matches!(
            heard("проиграй последнюю запись"),
            Some(RecordAction::Play { .. })
        ));
    }

    #[test]
    fn music_and_questions_are_left_alone() {
        assert_eq!(heard("стоп"), None);
        assert_eq!(heard("включи запись концерта queen"), None);
        assert_eq!(heard("что такое запись"), None);
    }
}
