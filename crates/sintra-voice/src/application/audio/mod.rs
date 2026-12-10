//! Audio from a voice platform to the speech engine's format.

pub mod framer;
pub mod pipeline;

pub use framer::Framer;
pub use pipeline::SpeakerPipeline;
