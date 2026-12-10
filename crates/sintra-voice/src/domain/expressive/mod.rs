//! Expressive speech: tags the agent writes in a spoken reply, such as
//! `[радостно]`, `[whisper]`, `[пауза 400]` or `[sound:bruh]`, to color
//! its voice and play sound effects. The voice room reads them into
//! [`Cue`]s; text channels get the reply with the tags [`strip`]ped.

pub mod guide;
pub mod markup;
pub mod prosody;
pub mod tag;
pub mod tone;

pub use guide::guide;
pub use markup::{BREATH, Cue, Markup, strip};
pub use prosody::{Mood, Prosody, Tempo, Voicing, Volume};
pub use tag::Tag;
pub use tone::Tone;
