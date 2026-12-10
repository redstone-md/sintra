//! The system-prompt block that teaches the agent the tags, built from the
//! vocabulary so the two never drift apart.

use super::tag::{Tag, WORDS};

/// Most sound names listed in the prompt; the rest still play by name.
const MAX_TAUGHT: usize = 40;

/// The block for a spoken reply. `sounds` are the names of the sounds that
/// can play, soundpad sounds and built-in tones; none leaves the sound tag
/// out.
pub fn guide(sounds: &[String]) -> String {
    let moods = names(|tag| matches!(tag, Tag::Mood(_)));
    let manner = names(|tag| matches!(tag, Tag::Volume(_) | Tag::Tempo(_)));
    let reset = names(|tag| *tag == Tag::Reset);
    let mut block = format!(
        "<expressive_voice>\n\
         You may color your voice with tags in square brackets; they are not read aloud. \
         English and Russian forms are equal.\n\
         - Mood, held until another mood or {reset}: {moods}.\n\
         - Volume and pace, held the same way: {manner}.\n\
         - [pause 500] or [пауза 500]: silence in milliseconds.\n"
    );
    if !sounds.is_empty() {
        let list = sounds
            .iter()
            .take(MAX_TAUGHT)
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        block.push_str(&format!(
            "- [sound:NAME] or [звук:NAME] plays a short sound, such as a meme sound when \
             something is funny or a failure: {list}.\n"
        ));
    }
    block.push_str(
        "Use them sparingly, at most two per reply and only where a person's voice would \
         change, as in [happy] Done! The voice changes only a little, so let your words \
         and punctuation carry the feeling. Never mention or explain the tags.\n</expressive_voice>",
    );
    block
}

/// The taught names of the word tags `pick` selects, as `[en]/[ru]`.
fn names(pick: impl Fn(&Tag) -> bool) -> String {
    WORDS
        .iter()
        .filter(|word| pick(&word.tag))
        .map(|word| format!("[{}]/[{}]", word.en[0], word.ru[0]))
        .collect::<Vec<_>>()
        .join(" ")
}
