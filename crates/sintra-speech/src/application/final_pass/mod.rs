//! The final pass: an utterance's whole audio goes to a final recognizer
//! (NVIDIA's hosted Whisper) once its turn has ended, and its text replaces
//! the streaming model's final. Partials stay local, so barge-in and the
//! addressing checks never wait for the network.
//!
//! The call runs on the async runtime, not on the stream's blocking thread,
//! so the stream keeps listening meanwhile. Finals of one stream stay in
//! order through one queue per stream; activity and partials of the next
//! utterance may arrive before the previous final, which the core accepts.
//! Any failure, timeout or invented-looking text gives the local final; a
//! failing recognizer is skipped for a while (see [`breaker`]).

mod breaker;

use crate::domain::final_recognizer::{FinalFailure, FinalRecognizer, looks_invented};
use breaker::Breaker;
use sintra_config::CloudLanguage;
use sintra_shared::Locale;
use sintra_speech_protocol::{SpeechToCore, StreamId, TranscriptInfo};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Longest utterance sent: Whisper reads 30-second windows, and a longer
/// one is rarely a command.
pub const MAX_SECONDS: u32 = 30;
/// Finals waiting per stream. A stream ends a turn at most every half
/// second, so this is never reached while the recognizer answers in time.
const QUEUE: usize = 8;

/// A finished utterance waiting for its final text.
pub struct Pending {
    /// Its stream.
    pub stream: StreamId,
    /// Its language.
    pub locale: Locale,
    /// The local streaming model's final, the fallback.
    pub local: String,
    /// Timing and confidence of the local final.
    pub info: TranscriptInfo,
    /// The utterance, 16 kHz mono.
    pub pcm: Vec<i16>,
    /// When the turn ended, for `decode_ms`.
    pub decided: Instant,
}

impl Pending {
    /// The `Final` event with `text`, timed from the end of the turn.
    fn into_final(self, text: String) -> SpeechToCore {
        crate::application::stats::final_ms("cloud", self.decided.elapsed());
        let decode_ms = self.decided.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
        SpeechToCore::Final {
            stream: self.stream,
            info: TranscriptInfo {
                decode_ms,
                ..self.info
            },
            text,
            locale: self.locale,
        }
    }
}

/// A final recognizer with its time limit, language choice and breaker,
/// shared by every stream.
pub struct FinalPass {
    recognizer: Arc<dyn FinalRecognizer>,
    language: CloudLanguage,
    timeout: Duration,
    breaker: Mutex<Breaker>,
}

impl FinalPass {
    /// A pass over `recognizer`. `timeout` bounds each call, whatever the
    /// recognizer's own limit.
    pub fn new(
        recognizer: Arc<dyn FinalRecognizer>,
        language: CloudLanguage,
        timeout: Duration,
    ) -> Arc<Self> {
        Arc::new(Self {
            recognizer,
            language,
            timeout,
            breaker: Mutex::default(),
        })
    }

    /// The final text of `pending`: the recognizer's when it answers in time
    /// with believable text, otherwise the local one.
    pub async fn finish(&self, pending: &Pending) -> String {
        if !self.breaker().allows(Instant::now()) {
            return pending.local.clone();
        }
        let language = match self.language {
            CloudLanguage::Locale => Some(pending.locale),
            CloudLanguage::Multi => None,
        };
        let started = Instant::now();
        let call = self.recognizer.recognize(&pending.pcm, language);
        let result = match tokio::time::timeout(self.timeout, call).await {
            Ok(result) => result,
            Err(_) => Err(FinalFailure::Timeout),
        };
        let ms = started.elapsed().as_millis();
        match result {
            Ok(text) => {
                self.breaker().succeeded();
                let text = text.trim();
                if text.is_empty() || looks_invented(text, &pending.local) {
                    tracing::debug!(
                        recognizer = self.recognizer.name(),
                        ms,
                        "kept the local final"
                    );
                    return pending.local.clone();
                }
                tracing::debug!(
                    recognizer = self.recognizer.name(),
                    ms,
                    "final from the cloud"
                );
                text.to_owned()
            }
            Err(failure) => {
                let opened = self.breaker().failed(&failure, Instant::now());
                if let Some(pause) = opened {
                    tracing::warn!(
                        recognizer = self.recognizer.name(),
                        %failure,
                        pause_secs = pause.as_secs(),
                        "final recognizer failing; using local finals for a while"
                    );
                } else {
                    tracing::info!(recognizer = self.recognizer.name(), %failure, ms, "used the local final");
                }
                pending.local.clone()
            }
        }
    }

    /// A queue for one stream that sends its finals to `out` in order.
    /// Must be called inside a Tokio runtime.
    pub fn queue(self: &Arc<Self>, out: mpsc::Sender<SpeechToCore>) -> FinalQueue {
        let (input, mut rx) = mpsc::channel::<Pending>(QUEUE);
        let pass = self.clone();
        tokio::spawn(async move {
            while let Some(pending) = rx.recv().await {
                let text = pass.finish(&pending).await;
                if out.send(pending.into_final(text)).await.is_err() {
                    return;
                }
            }
        });
        FinalQueue { input }
    }

    fn breaker(&self) -> std::sync::MutexGuard<'_, Breaker> {
        self.breaker.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The sending end of one stream's final queue.
pub struct FinalQueue {
    input: mpsc::Sender<Pending>,
}

impl FinalQueue {
    /// Queues an utterance from the stream's blocking thread. When the queue
    /// is gone the local final is emitted right away instead.
    pub fn submit(&self, pending: Pending, emit: &mut dyn FnMut(SpeechToCore)) {
        if let Err(mpsc::error::SendError(pending)) = self.input.blocking_send(pending) {
            let local = pending.local.clone();
            emit(pending.into_final(local));
        }
    }
}

#[cfg(test)]
mod tests;
