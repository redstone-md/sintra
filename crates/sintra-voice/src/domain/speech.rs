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
    SynthesisId,
};
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::broadcast;

/// Events buffered per subscriber before the slowest one starts losing them.
pub const EVENT_BUFFER: usize = 1024;

/// A speech engine reachable from the core.
#[async_trait]
pub trait SpeechPort: Send + Sync {
    /// Sends one message. Fails when the engine is unreachable; callers drop
    /// audio then rather than buffer it, because stale speech is useless.
    async fn send(&self, message: CoreToSpeech) -> Result<(), DomainError>;

    /// Events for every stream and synthesis request; each room keeps the
    /// ones whose ids it allocated.
    fn subscribe(&self) -> broadcast::Receiver<SpeechToCore>;
}

/// A process-wide id for a new stream or synthesis request, so rooms sharing
/// one engine never collide.
pub fn next_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
