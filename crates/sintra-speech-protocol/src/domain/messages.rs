//! Protocol between `sintra` and `sintra-speech`.
//!
//! `sintra-speech` is a separate process: it holds ONNX Runtime, sherpa-onnx and the
//! espeak-ng phonemizer, so a native crash cannot take the agent down, and it can run
//! on another machine in the LAN. Audio is 16 kHz mono signed 16-bit PCM in 20 ms
//! frames. Streams are independent: one per Discord speaker or per device.
//! [`wire`] frames the messages on the socket.

pub mod wire;

use serde::{Deserialize, Serialize};
use sintra_shared::Locale;

/// Bumped on any incompatible change; both sides refuse a mismatch at handshake.
pub const PROTOCOL_VERSION: u16 = 1;

/// Sample rate of all PCM in this protocol.
pub const SAMPLE_RATE: u32 = 16_000;

/// Samples in one 20 ms frame at [`SAMPLE_RATE`].
pub const FRAME_SAMPLES: usize = 320;

/// Identifies one audio input stream, such as one Discord speaker.
pub type StreamId = u64;

/// Identifies one synthesis request.
pub type SynthesisId = u64;

/// What to listen for in a stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListenOptions {
    /// Run keyword spotting for the wake word.
    pub wake_word: bool,
    /// Run streaming recognition and send partial transcripts.
    pub transcribe: bool,
}

/// Messages from the core to the speech process.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CoreToSpeech {
    /// First message on a connection.
    Hello {
        /// Must equal [`PROTOCOL_VERSION`].
        version: u16,
    },
    /// Starts an input stream.
    Open {
        /// New stream id.
        stream: StreamId,
        /// Expected language, if known from the speaker's profile.
        locale: Option<Locale>,
        /// What to run on the stream.
        listen: ListenOptions,
    },
    /// One 20 ms frame.
    Audio {
        /// Target stream.
        stream: StreamId,
        /// 320 samples.
        pcm: Vec<i16>,
    },
    /// Ends an input stream and frees its decoder.
    Close {
        /// Stream to close.
        stream: StreamId,
    },
    /// Speaks text. Sent clause by clause while the LLM is still generating.
    Synthesize {
        /// New request id.
        id: SynthesisId,
        /// Voice language.
        locale: Locale,
        /// Text of one clause or sentence.
        text: String,
    },
    /// Drops queued synthesis, used for barge-in.
    Cancel {
        /// Request to cancel.
        id: SynthesisId,
    },
}

/// Messages from the speech process to the core.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SpeechToCore {
    /// Answer to [`CoreToSpeech::Hello`].
    Ready {
        /// The speech process's protocol version.
        version: u16,
    },
    /// Voice activity changed.
    Activity {
        /// Source stream.
        stream: StreamId,
        /// True when speech started, false when the end of the turn was detected.
        speaking: bool,
    },
    /// The wake word was heard.
    Wake {
        /// Source stream.
        stream: StreamId,
        /// Which keyword fired.
        keyword: String,
    },
    /// Unstable transcript while the person is still talking.
    Partial {
        /// Source stream.
        stream: StreamId,
        /// Text so far.
        text: String,
    },
    /// Final transcript of a turn.
    Final {
        /// Source stream.
        stream: StreamId,
        /// Transcript.
        text: String,
        /// Detected language.
        locale: Locale,
    },
    /// Synthesized audio.
    Speech {
        /// Request this audio belongs to.
        id: SynthesisId,
        /// PCM chunk at [`SAMPLE_RATE`].
        pcm: Vec<i16>,
        /// True on the last chunk of the request.
        last: bool,
    },
    /// A recoverable failure, such as a missing model.
    Error {
        /// Log-safe description.
        message: String,
    },
}
