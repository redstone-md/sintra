//! Audio from a voice platform to the speech engine's format.

pub mod framer;
pub mod pipeline;
pub mod resample;

pub use framer::Framer;
pub use pipeline::SpeakerPipeline;
pub use resample::{resample, to_f32, to_i16, to_stereo_i16};
