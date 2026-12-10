//! The words of one language that [`super::TimerGrammar`] interprets.

/// A time unit and the token stems that name it.
#[derive(Debug)]
pub struct Unit {
    /// Seconds in one unit.
    pub seconds: u64,
    /// Token prefixes: "минут" matches "минуту", "минуты", "минут".
    pub stems: &'static [&'static str],
}

/// Timer words of one language. Matching is on whole normalized tokens,
/// except [`Unit::stems`] and [`TimerLexicon::timer`], which are prefixes.
#[derive(Debug)]
pub struct TimerLexicon {
    /// Prefixes of the word "timer": "таймер" covers "таймера", "таймере".
    pub timer: &'static [&'static str],
    /// Verbs that mean "start a timer" on their own: "засеки".
    pub start: &'static [&'static str],
    /// Words that cancel: "отмени", "cancel".
    pub cancel: &'static [&'static str],
    /// Words that ask what is left: "сколько", "left".
    pub remaining: &'static [&'static str],
    /// Time units.
    pub units: &'static [Unit],
    /// Tokens that are a whole duration: "полчаса".
    pub whole: &'static [(&'static str, u64)],
    /// Tokens meaning half of the next unit: "half" in "half an hour".
    pub half: &'static [&'static str],
    /// Tokens meaning one and a half of the next unit: "полтора".
    pub one_and_half: &'static [&'static str],
    /// Tokens meaning one of the next unit: "a", "an".
    pub one: &'static [&'static str],
    /// Phrases after which the rest is the timer's name: "called".
    pub named: &'static [&'static str],
    /// Tokens that are neither a name nor a duration: "на", "for", "please".
    pub filler: &'static [&'static str],
    /// Tokens that join parts of a duration: "и", "and".
    pub and: &'static [&'static str],
}
