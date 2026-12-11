//! When a pause is not the end of a turn.
//!
//! People pause mid-phrase, most often right after a conjunction or a
//! preposition ("включи музыку и ... сделай потише", "remind me to ... call
//! mum"). Ending the turn there hands the agent half a request, so a turn
//! whose text so far ends on such a word is held open a little longer.

/// Extra silence a turn ending on a continuation word waits for, in ms. It
/// must fit in the 700 ms the core's silence tail adds to the end-of-turn
/// silence (`TAIL_MARGIN` in sintra-channels), of which Silero uses under
/// 100 ms: after the tail the engine gets no audio to end a held turn with.
pub const HOLD_MS: u32 = 500;

/// Words after which a phrase rarely ends, Russian and English, including
/// hesitations.
const CONTINUATIONS: &str = "и а но или в во на с со к ко по за из у о об от до для про под \
    над при без что чтобы как когда если потом ну э эм мм \
    and or but the a an to of in on at for with from about into my your uh um er";

/// Whether a turn whose text so far is `partial` should wait for more.
pub fn continues(partial: &str) -> bool {
    partial
        .split_whitespace()
        .next_back()
        .is_some_and(|last| CONTINUATIONS.split_whitespace().any(|w| w == last))
}

#[cfg(test)]
mod tests {
    use super::continues;

    #[test]
    fn a_phrase_ending_on_a_conjunction_or_preposition_continues() {
        assert!(continues("включи музыку и"));
        assert!(continues("remind me to"));
        assert!(!continues("включи музыку"));
        assert!(!continues(""));
    }
}
