//! Expressive speech after the markup is read: voicing synthesized speech,
//! the sound effects, and rendering a whole reply for an audition.

pub mod audition;
pub mod clip;
pub mod shape;
pub mod sounds;
pub mod whisper;

pub use audition::{Audition, Rendered, Step};
pub use clip::Clip;
pub use shape::shape;
pub use sounds::SoundBank;
