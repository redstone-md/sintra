//! A request spoken in a voice room.

/// What a voice turn asks: the words, and who is in the room.
#[derive(Debug, Clone, Copy)]
pub struct SpokenRequest<'a> {
    /// The user message: one `[Name] text` line per phrase, oldest first.
    pub text: &'a str,
    /// Who is in the room and who speaks now, added to the system prompt so
    /// the model knows whom each name in the history belongs to.
    pub room: Option<&'a str>,
}
