//! Messages between the core and the speech process.

use crate::domain::stats::StatSample;
use serde::{Deserialize, Serialize};
use sintra_shared::Locale;

/// Bumped on any incompatible change; both sides refuse a mismatch at handshake.
/// Version 2 added the voice and speed of [`CoreToSpeech::Synthesize`];
/// version 3 added [`CoreToSpeech::Stats`] and [`SpeechToCore::Stats`].
pub const PROTOCOL_VERSION: u16 = 3;

/// Slowest speaking rate a request may ask for, as a factor of normal.
pub const MIN_SPEED: f32 = 0.5;

/// Fastest speaking rate a request may ask for.
pub const MAX_SPEED: f32 = 2.0;

/// Sample rate of all PCM sent to the speech process.
pub const SAMPLE_RATE: u32 = 16_000;

/// Samples in one 20 ms input frame at [`SAMPLE_RATE`].
pub const FRAME_SAMPLES: usize = 320;

/// Identifies one audio input stream, such as one Discord speaker.
pub type StreamId = u64;

/// Identifies one synthesis request.
pub type SynthesisId = u64;

/// What to listen for in a stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListenOptions {
    /// Run keyword spotting for the wake word (not implemented yet; ignored).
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
        /// Name and version of the client, for logs.
        client: String,
    },
    /// Asks for a [`SpeechToCore::Health`] answer.
    Health,
    /// Starts an input stream.
    Open {
        /// New stream id.
        stream: StreamId,
        /// Expected language, if known from the speaker's profile; otherwise
        /// the configured default language.
        locale: Option<Locale>,
        /// What to run on the stream.
        listen: ListenOptions,
    },
    /// Changes the language of a stream from its next utterance on, for example
    /// after the speaker addressed Sintra in the other language.
    SetLocale {
        /// Target stream.
        stream: StreamId,
        /// New language.
        locale: Locale,
    },
    /// One 20 ms frame.
    Audio {
        /// Target stream.
        stream: StreamId,
        /// [`FRAME_SAMPLES`] samples at [`SAMPLE_RATE`]; other lengths are accepted.
        pcm: Vec<i16>,
    },
    /// Ends an input stream; a turn in progress is finished first.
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
        /// Catalog name of the voice, such as `piper-ru-irina`; `None` or a
        /// voice that is not installed uses the language's configured voice.
        voice: Option<String>,
        /// Speaking rate as a factor of normal, clamped to
        /// [`MIN_SPEED`]-[`MAX_SPEED`]; `None` uses `[speech] tts_speed`.
        speed: Option<f32>,
    },
    /// Drops queued or running synthesis, used for barge-in.
    Cancel {
        /// Request to cancel.
        id: SynthesisId,
    },
    /// Asks for a [`SpeechToCore::Stats`] answer with the metrics recorded
    /// since the previous one.
    Stats,
}

/// Timing and quality of a final transcript.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TranscriptInfo {
    /// Start of the utterance, in ms since the stream opened.
    pub start_ms: u64,
    /// End of the utterance (end of speech, before the end-of-turn silence).
    pub end_ms: u64,
    /// Time from the end-of-turn decision to the final text, in ms.
    pub decode_ms: u32,
    /// Rough confidence in 0-1. The streaming transducers give no scores, so
    /// this is a heuristic from tokens per second of speech; treat it as a hint.
    pub confidence: f32,
}

/// Messages from the speech process to the core.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SpeechToCore {
    /// Answer to [`CoreToSpeech::Hello`].
    Ready {
        /// The speech process's protocol version.
        version: u16,
        /// Name and version of the server, for logs.
        server: String,
        /// Languages with a loaded recognizer.
        stt: Vec<Locale>,
        /// Languages with a loaded voice.
        tts: Vec<Locale>,
    },
    /// Answer to [`CoreToSpeech::Health`].
    Health {
        /// Open input streams on this connection.
        streams: u32,
        /// Seconds since the process started.
        uptime_secs: u64,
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
        /// Text so far, lower case.
        text: String,
    },
    /// Final transcript of a turn.
    Final {
        /// Source stream.
        stream: StreamId,
        /// Transcript, lower case, without punctuation.
        text: String,
        /// Language of the model that produced it.
        locale: Locale,
        /// Timings and confidence.
        info: TranscriptInfo,
    },
    /// Synthesized audio, in order, at most one second per message.
    Speech {
        /// Request this audio belongs to.
        id: SynthesisId,
        /// Mono PCM chunk.
        pcm: Vec<i16>,
        /// Sample rate of `pcm`: the voice's native rate (22050 Hz for Piper
        /// medium voices, 16000 Hz for low ones).
        sample_rate: u32,
        /// True on the last chunk of the request, which may be empty.
        last: bool,
    },
    /// Input frames were dropped because a stream's queue was full: the
    /// speech process cannot keep up with real time.
    Dropped {
        /// Source stream.
        stream: StreamId,
        /// Frames dropped since the previous notice.
        frames: u32,
    },
    /// Answer to [`CoreToSpeech::Stats`]: stage timings and busy time.
    Stats {
        /// Series recorded since the previous answer.
        samples: Vec<StatSample>,
    },
    /// A recoverable failure, such as a missing model or an unknown stream.
    Error {
        /// Stream the error belongs to, if any.
        stream: Option<StreamId>,
        /// Synthesis request the error belongs to, if any.
        id: Option<SynthesisId>,
        /// Log-safe description.
        message: String,
    },
}
