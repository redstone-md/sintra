//! What a play request asks for, decided from its words alone.

/// The kind of a play request, which decides the sources and the search text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestKind {
    /// A web link.
    Link,
    /// Only filler such as "музыку" or "something": no literal search makes
    /// sense, so the player repeats the last request or a configured default.
    Generic,
    /// A genre or mood that internet radio serves by this tag.
    Station {
        /// The radio-browser tag, such as `jazz` or `classic rock`.
        tag: String,
    },
    /// A genre with a modifier radio tags do not carry ("реп классика"):
    /// a catalogue search for a mix.
    Mix {
        /// The radio tag of the genre alone, such as `hip hop`.
        genre: String,
        /// The English search text, such as `classic hip hop mix`.
        search: String,
    },
    /// An artist, a track or both: a catalogue search, best title match first.
    Specific,
}
