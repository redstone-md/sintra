//! The synthesis queue of one connection.
//!
//! Requests are spoken one after another on a blocking thread, in the order
//! the core sent them, because they are clauses of one reply. A cancelled
//! request stops at the next sentence boundary (or is skipped if it has not
//! started) and still ends with an empty `last` chunk, so the core can always
//! close it.

use crate::application::engines::Engines;
use crate::domain::pcm::to_i16;
use sintra_shared::Locale;
use sintra_speech_protocol::{SpeechToCore, SynthesisId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use tokio::sync::mpsc;

/// Requests waiting beyond this are refused: the core sends clauses as the
/// LLM produces them, so a long queue means the voice cannot keep up.
const MAX_QUEUED: usize = 64;

struct Job {
    id: SynthesisId,
    locale: Locale,
    text: String,
    cancelled: Arc<AtomicBool>,
}

/// Queue handle owned by the connection.
pub struct SynthesisQueue {
    jobs: mpsc::Sender<Job>,
    flags: Arc<Mutex<HashMap<SynthesisId, Arc<AtomicBool>>>>,
}

impl SynthesisQueue {
    /// Starts the worker thread; audio goes to `out`.
    pub fn start(engines: Arc<Engines>, out: mpsc::Sender<SpeechToCore>) -> Self {
        let (jobs, mut rx) = mpsc::channel::<Job>(MAX_QUEUED);
        let flags: Arc<Mutex<HashMap<SynthesisId, Arc<AtomicBool>>>> = Arc::default();
        let worker_flags = flags.clone();
        tokio::task::spawn_blocking(move || {
            while let Some(job) = rx.blocking_recv() {
                let id = job.id;
                speak(&engines, job, &out);
                worker_flags
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .remove(&id);
            }
        });
        Self { jobs, flags }
    }

    /// Queues a request; refuses it when the queue is full.
    pub fn submit(&self, id: SynthesisId, locale: Locale, text: String) -> Result<(), String> {
        let cancelled = Arc::new(AtomicBool::new(false));
        self.flags
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id, cancelled.clone());
        let job = Job {
            id,
            locale,
            text,
            cancelled,
        };
        self.jobs.try_send(job).map_err(|_| {
            self.flags
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&id);
            "synthesis queue is full".to_string()
        })
    }

    /// Cancels a queued or running request; unknown ids are ignored.
    pub fn cancel(&self, id: SynthesisId) {
        if let Some(flag) = self
            .flags
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&id)
        {
            flag.store(true, Ordering::SeqCst);
        }
    }
}

/// Speaks one request, streaming audio to `out` in chunks of at most a second.
fn speak(engines: &Engines, job: Job, out: &mpsc::Sender<SpeechToCore>) {
    let id = job.id;
    let locale = engines.pick(&engines.tts, Some(job.locale));
    let voice = engines.tts.get(&locale).cloned();
    let mut sample_rate = 0;
    if let Some(voice) = voice.filter(|_| !job.cancelled.load(Ordering::SeqCst)) {
        sample_rate = voice.sample_rate();
        let chunk_out = out.clone();
        let cancelled = job.cancelled.clone();
        let sink = Box::new(move |samples: &[f32]| {
            if cancelled.load(Ordering::SeqCst) {
                return false;
            }
            for chunk in samples.chunks(sample_rate as usize) {
                let message = SpeechToCore::Speech {
                    id,
                    pcm: to_i16(chunk),
                    sample_rate,
                    last: false,
                };
                if chunk_out.blocking_send(message).is_err() {
                    return false;
                }
            }
            !cancelled.load(Ordering::SeqCst)
        });
        // A cancelled run may end in an error from the engine; that is expected.
        if let Err(message) = voice.speak(&job.text, sink)
            && !job.cancelled.load(Ordering::SeqCst)
        {
            let _ = out.blocking_send(SpeechToCore::Error {
                stream: None,
                id: Some(id),
                message,
            });
        }
    } else if !job.cancelled.load(Ordering::SeqCst) {
        let _ = out.blocking_send(SpeechToCore::Error {
            stream: None,
            id: Some(id),
            message: "no voice is loaded".into(),
        });
    }
    let _ = out.blocking_send(SpeechToCore::Speech {
        id,
        pcm: Vec::new(),
        sample_rate,
        last: true,
    });
}
