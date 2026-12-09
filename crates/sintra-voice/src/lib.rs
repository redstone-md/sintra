//! Voice domain.
//!
//! A transcript from any voice channel first passes [`Addressing`] (was Sintra
//! spoken to?), then the [`FastPath`] (a music or volume command answered in
//! milliseconds without the LLM). Everything else goes to the agent.

pub mod application;
pub mod domain;

pub use application::fast_path::FastPath;
pub use application::interpreter::{Interpretation, PhraseInterpreter};
pub use domain::addressing::{Addressed, Addressing};
pub use domain::intent::{FastIntent, VolumeChange};
pub use domain::typed::JUNCTION;
