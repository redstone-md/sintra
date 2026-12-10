//! When speech in a voice room counts as meant for the assistant.

/// Active listening modes; any of them can trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListenModes {
    /// The wake word, from keyword spotting, arms the speaker's next phrase.
    pub wake: bool,
    /// The name at the start or end of a phrase, matched on the transcript.
    pub addressed: bool,
    /// Every phrase, for one-to-one calls.
    pub open: bool,
}

impl Default for ListenModes {
    fn default() -> Self {
        Self {
            wake: true,
            addressed: true,
            open: false,
        }
    }
}
