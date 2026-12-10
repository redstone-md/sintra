//! The tag vocabulary: what the text inside square brackets may say.

use super::prosody::{Mood, Tempo, Volume};
use super::sound::Sound;
use crate::domain::normalize::normalize;
use std::time::Duration;

/// A pause with no length given.
pub const DEFAULT_PAUSE: Duration = Duration::from_millis(400);
/// Shortest and longest pause, so a typo cannot stall a reply.
const PAUSE_MS: std::ops::RangeInclusive<u64> = 100..=3000;
/// Words that start a sound or a pause tag.
const SOUND_WORDS: [&str; 2] = ["звук", "sound"];
const PAUSE_WORDS: [&str; 2] = ["пауза", "pause"];

/// What one tag asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    /// Change the mood from here on.
    Mood(Mood),
    /// Change the loudness from here on.
    Volume(Volume),
    /// Change the pace from here on.
    Tempo(Tempo),
    /// Back to the configured voice.
    Reset,
    /// Silence.
    Pause(Duration),
    /// A sound effect.
    Sound(Sound),
    /// A sound or pause tag whose value is not understood: dropped.
    Unknown,
}

/// A word tag with its Russian and English names, the taught one first.
pub struct Word {
    /// Russian names.
    pub ru: &'static [&'static str],
    /// English names.
    pub en: &'static [&'static str],
    /// What it does.
    pub tag: Tag,
}

/// Mood, volume and pace words.
pub const WORDS: &[Word] = &[
    word(
        &["радостно", "весело"],
        &["happy", "cheerful"],
        Tag::Mood(Mood::Happy),
    ),
    word(&["грустно", "печально"], &["sad"], Tag::Mood(Mood::Sad)),
    word(
        &["взволнованно", "восторженно"],
        &["excited"],
        Tag::Mood(Mood::Excited),
    ),
    word(&["спокойно"], &["calm"], Tag::Mood(Mood::Calm)),
    word(&["удивлённо"], &["surprised"], Tag::Mood(Mood::Surprised)),
    word(
        &["таинственно", "загадочно"],
        &["mysterious"],
        Tag::Mood(Mood::Mysterious),
    ),
    word(&["серьёзно"], &["serious"], Tag::Mood(Mood::Serious)),
    word(
        &["тихо"],
        &["soft", "quiet", "quietly"],
        Tag::Volume(Volume::Soft),
    ),
    word(&["громко"], &["loud", "loudly"], Tag::Volume(Volume::Loud)),
    word(
        &["шёпотом", "шёпот"],
        &["whisper"],
        Tag::Volume(Volume::Whisper),
    ),
    word(&["быстро"], &["fast", "quickly"], Tag::Tempo(Tempo::Fast)),
    word(&["медленно"], &["slow", "slowly"], Tag::Tempo(Tempo::Slow)),
    word(&["обычно"], &["normal"], Tag::Reset),
];

const fn word(ru: &'static [&'static str], en: &'static [&'static str], tag: Tag) -> Word {
    Word { ru, en, tag }
}

impl Tag {
    /// Reads the text between the brackets; `None` when it is no tag.
    pub fn parse(body: &str) -> Option<Self> {
        let text = normalize(body);
        let (head, rest) = text.split_once(' ').unwrap_or((&text, ""));
        if SOUND_WORDS.contains(&head) {
            return Some(Sound::named(rest).map_or(Self::Unknown, Self::Sound));
        }
        if PAUSE_WORDS.contains(&head) {
            // Read from the raw text: normalizing would split "1.5" in two.
            let raw = body.trim().to_lowercase();
            let value = raw
                .trim_start_matches(char::is_alphabetic)
                .trim_start_matches([':', '=', ' ']);
            return Some(Self::pause(value));
        }
        let word = WORDS.iter().find(|w| {
            w.ru.iter()
                .chain(w.en)
                .any(|alias| normalize(alias) == text)
        });
        word.map(|w| w.tag)
            .or_else(|| Sound::named(&text).map(Self::Sound))
    }

    /// A pause of "400", "400 мс" or "1.5 s"; nothing gives the default.
    fn pause(value: &str) -> Self {
        let value = value.trim();
        if value.is_empty() {
            return Self::Pause(DEFAULT_PAUSE);
        }
        let end = value
            .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
            .unwrap_or(value.len());
        let (number, unit) = value.split_at(end);
        let Ok(number) = number.replace(',', ".").parse::<f64>() else {
            return Self::Unknown;
        };
        let seconds = matches!(unit.trim(), "s" | "sec" | "с" | "сек");
        let millis = if seconds { number * 1000.0 } else { number };
        let millis = (millis.max(0.0) as u64).clamp(*PAUSE_MS.start(), *PAUSE_MS.end());
        Self::Pause(Duration::from_millis(millis))
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_PAUSE, Tag};
    use crate::domain::expressive::prosody::{Mood, Volume};
    use crate::domain::expressive::sound::Sound;
    use std::time::Duration;

    /// Russian and English spellings, ё or е, any case and the bracket
    /// styles models write all mean the same tag.
    #[test]
    fn both_languages_name_the_same_tags() {
        assert_eq!(Tag::parse("Шепотом"), Some(Tag::Volume(Volume::Whisper)));
        assert_eq!(Tag::parse("whisper"), Some(Tag::Volume(Volume::Whisper)));
        assert_eq!(Tag::parse("удивлённо"), Some(Tag::Mood(Mood::Surprised)));
        assert_eq!(Tag::parse("звук:смех"), Some(Tag::Sound(Sound::Laugh)));
        assert_eq!(
            Tag::parse("sound: drum roll"),
            Some(Tag::Sound(Sound::Drumroll))
        );
        assert_eq!(Tag::parse("фанфары"), Some(Tag::Sound(Sound::Fanfare)));
        assert_eq!(
            Tag::parse("пауза 800"),
            Some(Tag::Pause(Duration::from_millis(800)))
        );
        assert_eq!(
            Tag::parse("pause 1.5 s"),
            Some(Tag::Pause(Duration::from_millis(1500)))
        );
        assert_eq!(Tag::parse("pause"), Some(Tag::Pause(DEFAULT_PAUSE)));
        assert_eq!(
            Tag::parse("пауза 99999"),
            Some(Tag::Pause(Duration::from_secs(3)))
        );
        assert_eq!(Tag::parse("звук:мяу"), Some(Tag::Unknown));
        assert_eq!(Tag::parse("Alex"), None);
    }
}
