//! Implementations of [`SpeechPort`](crate::SpeechPort).

mod connection;
pub mod loopback;
pub mod socket;

pub use loopback::LoopbackSpeech;
pub use socket::SocketSpeech;
