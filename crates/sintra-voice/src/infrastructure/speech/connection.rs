//! One connection to `sintra-speech` over its Unix socket (or TCP in the
//! LAN), reconnected with backoff for as long as the client lives.

use super::stats::{STATS_EVERY, absorb};
use crate::domain::speech::{CoreToSpeech, SpeechToCore, StreamId};
use sintra_shared::DomainError;
use sintra_speech_protocol::{
    Endpoint, PROTOCOL_VERSION, ReadHalf, WriteHalf, read_frame, write_frame,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{broadcast, mpsc};

/// First wait before reconnecting; doubles up to [`MAX_BACKOFF`].
const MIN_BACKOFF: Duration = Duration::from_millis(500);
/// Longest wait between attempts, so a restarted engine is found quickly.
const MAX_BACKOFF: Duration = Duration::from_secs(10);
/// Longest wait for the engine's `Ready`.
const HANDSHAKE: Duration = Duration::from_secs(5);

/// State shared by the client and its connection task.
pub(super) struct Shared {
    pub endpoint: Endpoint,
    pub events: broadcast::Sender<SpeechToCore>,
    /// `Open` messages of live streams, replayed after a reconnect because a
    /// restarted engine has forgotten them.
    pub open: Mutex<HashMap<StreamId, CoreToSpeech>>,
    pub connected: AtomicBool,
    /// Why the last attempt to connect failed, while not connected.
    pub last_error: Mutex<Option<String>>,
    /// Whether the "not connected" warning was logged since the link was
    /// last up, so a room sending audio warns once, not every frame.
    pub warned: AtomicBool,
}

impl Shared {
    /// State shared by a client of `endpoint` and its connection task.
    pub fn new(endpoint: Endpoint, events: broadcast::Sender<SpeechToCore>) -> Self {
        Self {
            endpoint,
            events,
            open: Mutex::default(),
            connected: AtomicBool::new(false),
            last_error: Mutex::new(None),
            warned: AtomicBool::new(false),
        }
    }

    /// The last connection error, if the link is down because of one.
    pub fn last_error(&self) -> Option<String> {
        self.last_error
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    fn set_error(&self, error: Option<String>) {
        *self.last_error.lock().unwrap_or_else(|p| p.into_inner()) = error;
    }
}

/// Keeps a connection up and pumps messages until `outbox` closes.
pub(super) async fn run(shared: Arc<Shared>, mut outbox: mpsc::Receiver<CoreToSpeech>) {
    let mut backoff = MIN_BACKOFF;
    loop {
        match session(&shared, &mut outbox).await {
            Ok(()) => return,
            Err(error) => {
                shared.set_error(Some(error.message().to_owned()));
                if shared.connected.swap(false, Ordering::SeqCst) {
                    tracing::warn!(endpoint = %shared.endpoint, error = %error.message(), "speech engine disconnected");
                    backoff = MIN_BACKOFF;
                } else {
                    tracing::debug!(endpoint = %shared.endpoint, error = %error.message(), "speech engine unreachable");
                }
            }
        }
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(MAX_BACKOFF);
    }
}

/// One connection's life. `Ok` only when the client was dropped.
async fn session(
    shared: &Arc<Shared>,
    outbox: &mut mpsc::Receiver<CoreToSpeech>,
) -> Result<(), DomainError> {
    let (mut reader, mut writer) = shared
        .endpoint
        .connect()
        .await
        .map_err(|e| DomainError::unavailable(format!("cannot connect: {e}")))?;
    write(
        &mut writer,
        &CoreToSpeech::Hello {
            version: PROTOCOL_VERSION,
            client: format!("sintra/{}", env!("CARGO_PKG_VERSION")),
        },
    )
    .await?;
    let ready = tokio::time::timeout(HANDSHAKE, read(&mut reader))
        .await
        .map_err(|_| DomainError::unavailable("no handshake from the speech engine"))??;
    match &ready {
        SpeechToCore::Ready {
            version,
            server,
            stt,
            tts,
        } if *version == PROTOCOL_VERSION => {
            tracing::info!(%server, ?stt, ?tts, "speech engine ready");
        }
        SpeechToCore::Ready { version, .. } => {
            return Err(DomainError::invalid(format!(
                "speech protocol {version}, expected {PROTOCOL_VERSION}"
            )));
        }
        other => {
            return Err(DomainError::invalid(format!(
                "unexpected handshake {other:?}"
            )));
        }
    }
    let replay: Vec<CoreToSpeech> = shared
        .open
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .values()
        .cloned()
        .collect();
    for open in &replay {
        write(&mut writer, open).await?;
    }
    // Audio queued while disconnected is stale.
    while outbox.try_recv().is_ok() {}
    // Subscribers see every (re)connection: synthesis requests sent to the
    // previous engine, or dropped from the outbox just now, will never be
    // answered, and rooms must stop waiting for them.
    drop(shared.events.send(ready));
    shared.set_error(None);
    shared.warned.store(false, Ordering::SeqCst);
    shared.connected.store(true, Ordering::SeqCst);
    tracing::info!(endpoint = %shared.endpoint, "speech engine connected");
    // Reading runs in its own task: `read_exact` is not cancel-safe, so it
    // must not race the outbox in one `select!`.
    let events = shared.events.clone();
    let mut reading = tokio::spawn(async move {
        loop {
            match read(&mut reader).await {
                Ok(SpeechToCore::Stats { samples }) => absorb(samples),
                // Nobody subscribed yet is fine: rooms subscribe when they join.
                Ok(event) => drop(events.send(event)),
                Err(error) => return error,
            }
        }
    });
    let mut stats =
        tokio::time::interval_at(tokio::time::Instant::now() + STATS_EVERY, STATS_EVERY);
    let result = loop {
        tokio::select! {
            _ = stats.tick() => {
                if let Err(error) = write(&mut writer, &CoreToSpeech::Stats).await {
                    break Err(error);
                }
            }
            message = outbox.recv() => match message {
                Some(message) => {
                    if let Err(error) = write(&mut writer, &message).await {
                        break Err(error);
                    }
                }
                None => break Ok(()),
            },
            ended = &mut reading => {
                break Err(ended.unwrap_or_else(|_| DomainError::unavailable("reader stopped")));
            }
        }
    };
    reading.abort();
    result
}

async fn write(writer: &mut WriteHalf, message: &CoreToSpeech) -> Result<(), DomainError> {
    write_frame(writer, message)
        .await
        .map_err(|e| DomainError::unavailable(e.to_string()))
}

async fn read(reader: &mut ReadHalf) -> Result<SpeechToCore, DomainError> {
    read_frame(reader)
        .await
        .map_err(|e| DomainError::unavailable(e.to_string()))?
        .ok_or_else(|| DomainError::unavailable("the speech engine closed the connection"))
}
