//! Protocol between `sintra` and `sintra-speech`.
//!
//! `sintra-speech` is a separate process: it holds ONNX Runtime, sherpa-onnx and the
//! espeak-ng phonemizer, so a native crash cannot take the agent down, and it can run
//! on another machine in the LAN. Audio in is 16 kHz mono signed 16-bit PCM in 20 ms
//! frames. Streams are independent: one per Discord speaker or per device.
//!
//! On the wire every message is one frame: a 4-byte big-endian length followed by
//! the message encoded with `postcard`. The client sends [`CoreToSpeech::Hello`]
//! first and waits for [`SpeechToCore::Ready`].
//!
//! [`catalog`] lists the models both sides know by name, voices included.

pub mod domain;
pub mod infrastructure;

pub use domain::catalog;
pub use domain::messages::{
    CoreToSpeech, FRAME_SAMPLES, ListenOptions, MAX_SPEED, MIN_SPEED, PROTOCOL_VERSION,
    SAMPLE_RATE, SpeechToCore, StreamId, SynthesisId, TranscriptInfo,
};
pub use domain::stats::StatSample;
pub use infrastructure::codec::{FrameError, MAX_FRAME_BYTES, read_frame, write_frame};
pub use infrastructure::endpoint::{Endpoint, EndpointListener, ReadHalf, WriteHalf};
