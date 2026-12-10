//! Expressive speech: tags the agent writes in a spoken reply, such as
//! `[радостно]`, `[whisper]`, `[пауза 400]` or `[sound:laugh]`, to color
//! its voice and play sound effects. The voice room reads them into
//! [`Cue`]s; text channels get the reply with the tags [`strip`]ped.

pub mod guide;
pub mod markup;
pub mod prosody;
pub mod sound;
pub mod tag;

pub use guide::guide;
pub use markup::{Cue, Markup, strip};
pub use prosody::{Mood, Prosody, Tempo, Voicing, Volume};
pub use sound::Sound;
pub use tag::Tag;
