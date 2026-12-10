//! English timer phrases.

use super::lexicon::{TimerLexicon, Unit};

/// English words.
pub(super) static LEXICON: TimerLexicon = TimerLexicon {
    timer: &["timer"],
    start: &[],
    cancel: &["cancel", "stop", "delete", "remove", "clear", "kill"],
    remaining: &["left", "remaining", "how"],
    units: &[
        Unit {
            seconds: 1,
            stems: &["second", "sec"],
        },
        Unit {
            seconds: 60,
            stems: &["minute", "min"],
        },
        Unit {
            seconds: 3600,
            stems: &["hour", "hr"],
        },
    ],
    whole: &[],
    half: &["half"],
    one_and_half: &[],
    one: &["a", "an"],
    named: &["called", "named", "for the", "labeled"],
    filler: &[
        "set", "start", "put", "make", "create", "a", "an", "the", "my", "for", "on", "please",
        "me", "new", "one", "timer",
    ],
    and: &["and"],
};
