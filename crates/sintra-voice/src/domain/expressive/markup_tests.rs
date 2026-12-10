use super::{BREATH, Cue, Markup, strip};
use crate::domain::expressive::prosody::{Mood, Prosody, Voicing, Volume};
use std::time::Duration;

fn say(text: &str, voicing: Voicing) -> Cue {
    Cue::Say {
        text: text.to_owned(),
        prosody: voicing.prosody(),
    }
}

fn mood(mood: Mood) -> Voicing {
    Voicing {
        mood,
        ..Voicing::default()
    }
}

/// Tags become cues and are never left in the text to synthesize; unknown
/// tags disappear without a trace, and a change of voice mid-sentence
/// gets a breath.
#[test]
fn tags_become_cues_and_unknown_ones_vanish() {
    let mut markup = Markup::default();
    let cues = markup.read(
        "[радостно] Получилось! [звук:фанфары] [пауза 300] [shrug] Ну [Alex] и [шёпотом] секрет.",
    );
    let whisper = Voicing {
        volume: Volume::Whisper,
        ..mood(Mood::Happy)
    };
    assert_eq!(
        cues,
        [
            say("Получилось!", mood(Mood::Happy)),
            Cue::Sound("фанфары".to_owned()),
            Cue::Pause(Duration::from_millis(300)),
            say("Ну и", mood(Mood::Happy)),
            Cue::Pause(BREATH),
            say("секрет.", whisper),
        ]
    );
}

/// A mood holds for the rest of the reply until `[обычно]`, and a reply
/// without tags is spoken as it is.
#[test]
fn mood_carries_over_clauses_until_reset() {
    let mut markup = Markup::default();
    markup.read("[sad] Oh no.");
    assert_eq!(
        markup.read("It broke again."),
        [say("It broke again.", mood(Mood::Sad))]
    );
    assert_eq!(
        markup.read("[normal] Let's fix it. [sound: laugh]"),
        [
            Cue::Say {
                text: "Let's fix it.".to_owned(),
                prosody: Prosody::NEUTRAL,
            },
            Cue::Sound("laugh".to_owned()),
        ]
    );
}

/// Replies read on a screen lose the tags but keep links and other brackets.
#[test]
fn text_channels_never_show_tags() {
    assert_eq!(
        strip("[радостно] Готово [звук:успех]! Ссылка: [docs](https://x.y), сноска [1]."),
        "Готово! Ссылка: [docs](https://x.y), сноска [1]."
    );
    assert_eq!(strip("Привет [тихо] друг [sound:meow]"), "Привет друг");
    assert_eq!(strip("[Alex] said hi"), "[Alex] said hi");
}
