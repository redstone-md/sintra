//! The recorder of one room: a handle the voice side feeds without
//! waiting, and a thread that places, encodes and writes the audio a
//! moment behind real time, saves the manifest and enforces the limits.

use crate::application::library::RecordingLibrary;
use crate::application::session::Session;
use crate::domain::layer::{LayerKey, Participant};
use crate::domain::manifest::{Manifest, StopReason};
use crate::domain::pcm::{SAMPLE_RATE, mono_from_interleaved, mono_from_stereo_i16, samples};
use sintra_shared::DomainError;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender, TrySendError};
use std::time::{Duration, Instant};

/// Audio messages queued for the thread: about 20 s of one speaker. A full
/// queue drops audio rather than stall the voice tick.
const AUDIO_QUEUE: usize = 1_024;
/// How far behind real time frames are encoded, so audio that arrives a
/// little late still lands where it was heard.
const LAG_MS: u64 = 1_500;
/// How often the thread wakes when no audio comes.
const TICK: Duration = Duration::from_millis(100);
/// How often frames are encoded.
const ENCODE_EVERY: Duration = Duration::from_millis(250);
/// How often the manifest on disk is brought up to date.
const SNAPSHOT_EVERY: Duration = Duration::from_secs(5);
/// How often the folder's size is checked against `max_total_mb`.
const SIZE_EVERY: Duration = Duration::from_secs(30);

/// Told when a recording stops by itself: a limit or a write error.
pub trait RecorderEvents: Send + Sync {
    /// The recording ended; `manifest` is final, or `None` when even that
    /// could not be written.
    fn ended(&self, id: &str, reason: StopReason, manifest: Option<Manifest>);
}

/// Audio for a layer, at a sample position.
struct Audio {
    key: LayerKey,
    at: u64,
    pcm: Vec<f32>,
}

/// When the worker last did its periodic work.
struct Timers {
    encoded: Instant,
    saved: Instant,
    sized: Instant,
}

enum Control {
    Describe(Participant),
    Cut {
        key: LayerKey,
        at: u64,
    },
    Stop {
        reason: StopReason,
        reply: tokio::sync::oneshot::Sender<Option<Manifest>>,
    },
}

/// A running recording. Dropping it stops the recording as if the room
/// closed.
pub struct Recorder {
    id: String,
    started: Instant,
    audio: SyncSender<Audio>,
    control: Sender<Control>,
    dropped: Arc<AtomicU64>,
    alive: Arc<AtomicBool>,
    library: RecordingLibrary,
}

impl Recorder {
    /// Starts the thread for `session`.
    pub(crate) fn spawn(
        session: Session,
        library: RecordingLibrary,
        events: Arc<dyn RecorderEvents>,
    ) -> Result<Self, DomainError> {
        let (audio, audio_rx) = mpsc::sync_channel(AUDIO_QUEUE);
        let (control, control_rx) = mpsc::channel();
        let started = Instant::now();
        let dropped = Arc::new(AtomicU64::new(0));
        let alive = Arc::new(AtomicBool::new(true));
        let id = session.id().to_owned();
        let worker = Worker {
            session: Some(session),
            started,
            library: library.clone(),
            dropped: dropped.clone(),
            alive: alive.clone(),
            events,
        };
        std::thread::Builder::new()
            .name("sintra-recorder".into())
            .spawn(move || worker.run(&audio_rx, &control_rx))
            .map_err(|e| DomainError::unavailable(format!("cannot start the recorder: {e}")))?;
        Ok(Self {
            id,
            started,
            audio,
            control,
            dropped,
            alive,
            library,
        })
    }

    /// The recording's id.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// When it started.
    pub fn started(&self) -> Instant {
        self.started
    }

    /// Whether it still runs; false once a limit or an error stopped it.
    pub fn running(&self) -> bool {
        self.alive.load(Ordering::SeqCst)
    }

    /// A 20 ms tick of a speaker's decoded voice, 48 kHz interleaved stereo.
    pub fn voice(&self, user: u64, at: Instant, stereo: &[i16]) {
        self.send(LayerKey::Speaker(user), at, mono_from_stereo_i16(stereo));
    }

    /// A clip that starts playing at `at`: mono at 48 kHz.
    pub fn clip(&self, key: LayerKey, at: Instant, mono: Vec<f32>) {
        self.send(key, at, mono);
    }

    /// Music as songbird reads it: interleaved `f32` at 48 kHz, at the
    /// level it is played at.
    pub fn music(&self, at: Instant, interleaved: &[f32], channels: usize, gain: f32) {
        let mono = mono_from_interleaved(interleaved, channels, gain);
        self.send(LayerKey::Music, at, mono);
    }

    /// Names a speaker's layer.
    pub fn describe(&self, participant: Participant) {
        let _ = self.control.send(Control::Describe(participant));
    }

    /// Drops what `key`'s layer holds from `at` on: speech cut off.
    pub fn cut(&self, key: LayerKey, at: Instant) {
        let at = self.position(at);
        let _ = self.control.send(Control::Cut { key, at });
    }

    /// Stops and finalizes; the final manifest.
    pub async fn stop(&self, reason: StopReason) -> Result<Manifest, DomainError> {
        let (reply, answer) = tokio::sync::oneshot::channel();
        if self.control.send(Control::Stop { reason, reply }).is_ok()
            && let Ok(Some(manifest)) = answer.await
        {
            return Ok(manifest);
        }
        // Already stopped by a limit, or the thread is gone.
        self.library.get(&self.id)
    }

    fn send(&self, key: LayerKey, at: Instant, pcm: Vec<f32>) {
        let at = self.position(at);
        match self.audio.try_send(Audio { key, at, pcm }) {
            Ok(()) | Err(TrySendError::Disconnected(_)) => {}
            Err(TrySendError::Full(_)) => {
                if self.dropped.fetch_add(1, Ordering::Relaxed) == 0 {
                    tracing::warn!(recording = %self.id, "the recorder falls behind; dropping audio");
                }
            }
        }
    }

    fn position(&self, at: Instant) -> u64 {
        let elapsed = at.saturating_duration_since(self.started);
        (elapsed.as_micros() * u128::from(SAMPLE_RATE) / 1_000_000) as u64
    }
}

struct Worker {
    session: Option<Session>,
    started: Instant,
    library: RecordingLibrary,
    dropped: Arc<AtomicU64>,
    alive: Arc<AtomicBool>,
    events: Arc<dyn RecorderEvents>,
}

impl Worker {
    fn run(mut self, audio: &Receiver<Audio>, control: &Receiver<Control>) {
        let now = Instant::now();
        let mut timers = Timers {
            encoded: now,
            saved: now,
            sized: now,
        };
        let limit = samples(self.library.limits().max_duration.as_millis() as u64);
        loop {
            let result = match audio.recv_timeout(TICK) {
                Ok(Audio { key, at, pcm }) => self.session().push(key, at, pcm),
                Err(RecvTimeoutError::Timeout) => Ok(()),
                Err(RecvTimeoutError::Disconnected) => {
                    return self.end(StopReason::RoomClosed, None);
                }
            };
            while let Ok(message) = control.try_recv() {
                match message {
                    Control::Describe(participant) => self.session().describe(participant),
                    Control::Cut { key, at } => self.session().cut(key, at),
                    Control::Stop { reason, reply } => return self.end(reason, Some(reply)),
                }
            }
            let now = self.now();
            let stop = match result.and_then(|()| self.periodic(now, &mut timers)) {
                Ok(_) if now >= limit => Some(StopReason::TimeLimit),
                Ok(stop) => stop,
                Err(error) => {
                    tracing::warn!(%error, "cannot write the recording");
                    Some(StopReason::WriteError)
                }
            };
            if let Some(reason) = stop {
                return self.end(reason, None);
            }
        }
    }

    /// Encodes, saves the manifest and checks the folder size when due.
    fn periodic(&mut self, now: u64, timers: &mut Timers) -> std::io::Result<Option<StopReason>> {
        if timers.encoded.elapsed() >= ENCODE_EVERY {
            timers.encoded = Instant::now();
            self.session()
                .advance(now.saturating_sub(samples(LAG_MS)))?;
        }
        if timers.saved.elapsed() >= SNAPSHOT_EVERY {
            timers.saved = Instant::now();
            let dropped = self.dropped.load(Ordering::Relaxed);
            self.session().snapshot(dropped)?;
        }
        if timers.sized.elapsed() >= SIZE_EVERY {
            timers.sized = Instant::now();
            let id = self.session().id().to_owned();
            if self.library.over_size(&id) {
                return Ok(Some(StopReason::SizeLimit));
            }
        }
        Ok(None)
    }

    fn session(&mut self) -> &mut Session {
        self.session
            .as_mut()
            .expect("the session lives until the worker ends")
    }

    fn now(&self) -> u64 {
        let elapsed = self.started.elapsed();
        (elapsed.as_micros() * u128::from(SAMPLE_RATE) / 1_000_000) as u64
    }

    /// Finalizes; a stop someone asked for gets the manifest, any other
    /// end is reported to the room.
    fn end(
        mut self,
        reason: StopReason,
        reply: Option<tokio::sync::oneshot::Sender<Option<Manifest>>>,
    ) {
        let now = self.now();
        let dropped = self.dropped.load(Ordering::Relaxed);
        let Some(session) = self.session.take() else {
            return;
        };
        let id = session.id().to_owned();
        let manifest = match session.finish(now, reason, dropped) {
            Ok(manifest) => Some(manifest),
            Err(error) => {
                tracing::warn!(recording = %id, %error, "cannot finalize the recording");
                self.library.close_dangling(&id);
                None
            }
        };
        self.library.release(&id);
        self.alive.store(false, Ordering::SeqCst);
        tracing::info!(recording = %id, ?reason, "recording stopped");
        match reply {
            Some(reply) => {
                let _ = reply.send(manifest);
            }
            None => self.events.ended(&id, reason, manifest),
        }
    }
}
