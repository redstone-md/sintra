//! The system-prompt block that teaches the agent the tags, built from the
//! vocabulary so the two never drift apart.

use super::sound::Sound;
use super::tag::{Tag, WORDS};

/// The block for a spoken reply; `sounds` adds the sound tags.
pub fn guide(sounds: bool) -> String {
    let moods = names(|tag| matches!(tag, Tag::Mood(_)));
    let manner = names(|tag| matches!(tag, Tag::Volume(_) | Tag::Tempo(_)));
    let reset = names(|tag| tag == Tag::Reset);
    let mut block = format!(
        "<expressive_voice>\n\
         You may color your voice with tags in square brackets; they are not read aloud. \
         English and Russian forms are equal.\n\
         - Mood, held until another mood or {reset}: {moods}.\n\
         - Volume and pace, held the same way: {manner}.\n\
         - [pause 500] or [пауза 500]: silence in milliseconds.\n"
    );
    if sounds {
        let list = Sound::ALL
            .iter()
            .map(|s| format!("{}/{}", s.en()[0], s.ru()[0]))
            .collect::<Vec<_>>()
            .join(", ");
        block.push_str(&format!(
            "- [sound:NAME] or [звук:NAME] plays a short sound effect: {list}.\n"
        ));
    }
    block.push_str(
        "Use them sparingly, at most two per reply and only where a person's voice would \
         change, as in [happy] Done! Never mention or explain the tags.\n</expressive_voice>",
    );
    block
}

/// The taught names of the word tags `pick` selects, as `[en]/[ru]`.
fn names(pick: impl Fn(Tag) -> bool) -> String {
    WORDS
        .iter()
        .filter(|word| pick(word.tag))
        .map(|word| format!("[{}]/[{}]", word.en[0], word.ru[0]))
        .collect::<Vec<_>>()
        .join(" ")
}
