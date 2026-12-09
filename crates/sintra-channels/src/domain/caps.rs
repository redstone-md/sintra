//! What a channel can do.

/// Capability set of a channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Caps {
    /// Can edit a sent message, so replies can stream.
    pub edit: bool,
    /// Can show buttons, used for confirmations.
    pub buttons: bool,
    /// Has threads.
    pub threads: bool,
    /// Receives speech.
    pub voice_in: bool,
    /// Plays audio: speech and music.
    pub voice_out: bool,
    /// Knows which user produced each audio stream (Discord SSRC).
    pub per_speaker_audio: bool,
}
