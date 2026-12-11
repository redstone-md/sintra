//! Implementations of [`SpeechPort`](crate::SpeechPort).

mod connection;
pub mod loopback;
pub mod process;
pub mod socket;
mod stats;

pub use loopback::LoopbackSpeech;
pub use process::{SpeechCommand, SpeechProcess};
pub use socket::SocketSpeech;
