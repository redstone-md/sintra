//! The port between voice rooms and the speech engine (VAD, STT, TTS, wake word).
//!
//! Rooms send 16 kHz mono frames and synthesis requests as
//! [`CoreToSpeech`] messages and read [`SpeechToCore`] events. The engine runs
//! locally on the same machine; the port only moves messages, so a loopback
//! stub, the `sintra-speech` socket client or a test double all fit.

use async_trait::async_trait;
use sintra_shared::DomainError;
pub use sintra_speech_protocol::{
    CoreToSpeech, Endpoint, FRAME_SAMPLES, ListenOptions, SAMPLE_RATE, SpeechToCore, StreamId,
    SynthesisId, TranscriptInfo, catalog,
};
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::broadcast;

/// Events buffered per subscriber before the slowest one starts losing them.
pub const EVENT_BUFFER: usize = 1024;

/// How the core reaches the speech engine, for logs and status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeechLink {
    /// The engine answered the handshake and the socket is up.
    Connected,
    /// Not connected yet and no attempt failed.
    Connecting,
    /// The last attempt to connect or to complete the handshake failed.
    Unreachable,
    /// A stand-in that only logs; nothing is recognized.
    Loopback,
}

impl SpeechLink {
    /// A short lowercase name for log lines.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connected => "connected",
            Self::Connecting => "connecting",
            Self::Unreachable => "unreachable",
            Self::Loopback => "loopback",
        }
    }
}

/// A speech engine reachable from the core.
#[async_trait]
pub trait SpeechPort: Send + Sync {
    /// Sends one message. Fails when the engine is unreachable; callers drop
    /// audio then rather than buffer it, because stale speech is useless.
    async fn send(&self, message: CoreToSpeech) -> Result<(), DomainError>;

    /// Events for every stream and synthesis request; each room keeps the
    /// ones whose ids it allocated.
    fn subscribe(&self) -> broadcast::Receiver<SpeechToCore>;

    /// Starts the engine process if this port supervises one and it has
    /// not started yet. Called when the voice side comes online, so the
    /// models are loaded only when someone may speak.
    fn start(&self) {}

    /// The state of the link to the engine.
    fn link(&self) -> SpeechLink {
        SpeechLink::Connected
    }
}

/// A process-wide id for a new stream or synthesis request, so rooms sharing
/// one engine never collide.
pub fn next_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
