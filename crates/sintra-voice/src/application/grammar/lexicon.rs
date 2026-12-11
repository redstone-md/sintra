//! The words of one language that [`super::LexiconGrammar`] interprets.

use sintra_media::SourceKind;

/// Words and phrases of one language. Multi-word entries are space-separated and
/// matched against whole tokens.
#[derive(Debug)]
pub struct Lexicon {
    /// Tokens dropped at either edge: "пожалуйста", "please".
    pub polite: &'static [&'static str],
    /// Phrases dropped only at the start: "can you". At the end "you" is often part
    /// of a title, as in "play thank you".
    pub polite_lead: &'static [&'static str],
    /// Phrases that start a play request: "включи", "put on".
    pub play: &'static [&'static str],
    /// Phrases before a soundpad sound's name: «звук», "play sound".
    /// Longer phrases first, so «включи звук X» is not a music request.
    pub sound: &'static [&'static str],
    /// Quantity words right after a play verb that are not part of the query:
    /// "play some jazz" searches for "jazz".
    pub play_filler: &'static [&'static str],
    /// Objects of a play verb that are devices or tasks, not media: "свет",
    /// "the lights", «вотчер», «будильник». "включи свет" goes to the agent,
    /// which may control the smart home or the scheduler.
    pub non_media: &'static [&'static str],
    /// Pronouns that, right after a play verb, name who the action is for:
    /// «поставь себе вотчер», «поставь мне будильник». A title never starts
    /// with them, so the phrase goes to the agent.
    pub recipients: &'static [&'static str],
    /// Words that start a clause of their own anywhere in the query: personal
    /// subject pronouns and conjunctions («я походил», «потому что»). A music
    /// query is a name, not a sentence about the speaker, so such a phrase is
    /// conversation and goes to the agent. Empty where titles often hold them.
    pub clause_words: &'static [&'static str],
    /// Phrases naming a source, removed only at the end of the query: "на радио",
    /// "from spotify". In the middle they belong to a title ("video killed the radio
    /// star").
    pub sources: &'static [(&'static str, SourceKind)],
    /// Words that ask for radio when they start the query and are followed by genre
    /// words only, or by nothing: "включи радио", "включи радио джаз". Otherwise they
    /// are part of a title ("радио гага").
    pub radio: &'static [&'static str],
    /// Whole-utterance phrases per command.
    pub pause: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub resume: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub stop: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub skip: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub now_playing: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub mute: &'static [&'static str],
    /// See [`Lexicon::pause`].
    pub unmute: &'static [&'static str],
    /// Tokens that raise the volume on their own: "громче", "louder".
    pub louder: &'static [&'static str],
    /// Tokens that lower the volume on their own.
    pub quieter: &'static [&'static str],
    /// Particles that raise the volume only next to an anchor: "up" in "turn it up".
    pub up: &'static [&'static str],
    /// Particles that lower the volume only next to an anchor: "down".
    pub down: &'static [&'static str],
    /// Words that make [`Lexicon::up`] and [`Lexicon::down`] count: "turn", "volume".
    pub anchors: &'static [&'static str],
    /// Modifiers for a small step: "чуть", "bit".
    pub small: &'static [&'static str],
    /// Modifiers for a big step: "намного", "much".
    pub big: &'static [&'static str],
    /// Tokens that introduce an absolute level: "громкость", "volume".
    pub level: &'static [&'static str],
    /// Words that make a number an absolute percentage: "процентов", "percent".
    pub percent: &'static [&'static str],
    /// Other words a volume command may contain: "сделай", "на", "it", "by".
    pub volume_filler: &'static [&'static str],
}

impl Lexicon {
    /// Whether the token may appear in a volume command. A volume command consists of
    /// such tokens only, so "play louder than words" stays a play request.
    pub fn is_volume_word(&self, token: &str) -> bool {
        [
            self.louder,
            self.quieter,
            self.up,
            self.down,
            self.anchors,
            self.small,
            self.big,
            self.level,
            self.percent,
            self.volume_filler,
        ]
        .iter()
        .any(|set| set.contains(&token))
    }
}
