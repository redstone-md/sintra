//! The synthesis queue of one connection.
//!
//! Requests are spoken one after another on a blocking thread, in the order
//! the core sent them, because they are clauses of one reply. A cancelled
//! request stops at the next sentence boundary (or is skipped if it has not
//! started) and still ends with an empty `last` chunk, so the core can always
//! close it.

use crate::application::engines::Engines;
use crate::application::stats::SynthesisMeter;
use crate::application::voice_bank::Voice;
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

/// One request to speak.
pub struct Request {
    /// Request id.
    pub id: SynthesisId,
    /// Language of the text.
    pub locale: Locale,
    /// What to say.
    pub text: String,
    /// Catalog name of the voice, if the core chose one.
    pub voice: Option<String>,
    /// Speaking rate, if the core chose one.
    pub speed: Option<f32>,
}

struct Job {
    request: Request,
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
                let id = job.request.id;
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
    pub fn submit(&self, request: Request) -> Result<(), String> {
        let id = request.id;
        let cancelled = Arc::new(AtomicBool::new(false));
        self.flags
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id, cancelled.clone());
        let job = Job { request, cancelled };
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

/// Speaks one request and always closes it with an empty `last` chunk.
fn speak(engines: &Engines, job: Job, out: &mpsc::Sender<SpeechToCore>) {
    let request = &job.request;
    let mut sample_rate = 0;
    if !job.cancelled.load(Ordering::SeqCst) {
        let spoken = engines
            .tts
            .voice(request.locale, request.voice.as_deref(), request.speed)
            .and_then(|voice| {
                sample_rate = voice.synthesizer.sample_rate();
                stream(&voice, &job, sample_rate, out)
            });
        // A cancelled run may end in an error from the engine; that is expected.
        if let Err(message) = spoken
            && !job.cancelled.load(Ordering::SeqCst)
        {
            let _ = out.blocking_send(SpeechToCore::Error {
                stream: None,
                id: Some(request.id),
                message,
            });
        }
    }
    let _ = out.blocking_send(SpeechToCore::Speech {
        id: request.id,
        pcm: Vec::new(),
        sample_rate,
        last: true,
    });
}

/// Streams one request's audio to `out` in chunks of at most a second.
fn stream(
    voice: &Voice,
    job: &Job,
    sample_rate: u32,
    out: &mpsc::Sender<SpeechToCore>,
) -> Result<(), String> {
    let id = job.request.id;
    let chunk_out = out.clone();
    let cancelled = job.cancelled.clone();
    let meter = SynthesisMeter::start();
    let chunks = meter.clone();
    let sink = Box::new(move |samples: &[f32]| {
        if cancelled.load(Ordering::SeqCst) {
            return false;
        }
        chunks.chunk(samples.len());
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
    let spoken = voice.speak(&job.request.text, sink);
    meter.finish(voice.spec.name, sample_rate);
    spoken
}
