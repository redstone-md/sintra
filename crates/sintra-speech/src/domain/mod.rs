//! Models, settings and the engine ports, free of native code.

pub mod endpoint;
pub mod final_recognizer;
pub mod gain;
pub mod levels;
pub mod pcm;
pub mod polish;
pub mod ports;
pub mod settings;
pub mod text;
pub mod voice_cache;

/// The model catalog, shared with the core through the protocol crate.
pub use sintra_speech_protocol::catalog;
