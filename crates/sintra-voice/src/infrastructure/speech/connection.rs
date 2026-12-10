//! One connection to `sintra-speech` over a Unix socket, reconnected with
//! backoff for as long as the client lives.

use crate::domain::speech::{CoreToSpeech, SpeechToCore, StreamId};
use sintra_shared::DomainError;
use sintra_speech_protocol::PROTOCOL_VERSION;
use sintra_speech_protocol::wire::{self, HEADER_LEN};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{broadcast, mpsc};

/// First wait before reconnecting; doubles up to [`MAX_BACKOFF`].
const MIN_BACKOFF: Duration = Duration::from_millis(500);
/// Longest wait between attempts, so a restarted engine is found quickly.
const MAX_BACKOFF: Duration = Duration::from_secs(10);
/// Longest wait for the engine's `Ready`.
const HANDSHAKE: Duration = Duration::from_secs(5);

/// State shared by the client and its connection task.
pub(super) struct Shared {
    pub path: PathBuf,
    pub events: broadcast::Sender<SpeechToCore>,
    /// `Open` messages of live streams, replayed after a reconnect because a
    /// restarted engine has forgotten them.
    pub open: Mutex<HashMap<StreamId, CoreToSpeech>>,
    pub connected: AtomicBool,
}

/// Keeps a connection up and pumps messages until `outbox` closes.
pub(super) async fn run(shared: Arc<Shared>, mut outbox: mpsc::Receiver<CoreToSpeech>) {
    let mut backoff = MIN_BACKOFF;
    loop {
        match session(&shared, &mut outbox).await {
            Ok(()) => return,
            Err(error) => {
                if shared.connected.swap(false, Ordering::SeqCst) {
                    tracing::warn!(path = %shared.path.display(), error = %error.message(), "speech engine disconnected");
                    backoff = MIN_BACKOFF;
                } else {
                    tracing::debug!(path = %shared.path.display(), error = %error.message(), "speech engine unreachable");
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
    let stream = UnixStream::connect(&shared.path)
        .await
        .map_err(|e| DomainError::unavailable(format!("cannot connect: {e}")))?;
    let (mut reader, mut writer) = stream.into_split();
    write(
        &mut writer,
        &CoreToSpeech::Hello {
            version: PROTOCOL_VERSION,
        },
    )
    .await?;
    let ready = tokio::time::timeout(HANDSHAKE, read(&mut reader))
        .await
        .map_err(|_| DomainError::unavailable("no handshake from the speech engine"))??;
    match ready {
        SpeechToCore::Ready { version } if version == PROTOCOL_VERSION => {}
        SpeechToCore::Ready { version } => {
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
    shared.connected.store(true, Ordering::SeqCst);
    tracing::info!(path = %shared.path.display(), "speech engine connected");
    // Reading runs in its own task: `read_exact` is not cancel-safe, so it
    // must not race the outbox in one `select!`.
    let events = shared.events.clone();
    let mut reading = tokio::spawn(async move {
        loop {
            match read(&mut reader).await {
                // Nobody subscribed yet is fine: rooms subscribe when they join.
                Ok(event) => drop(events.send(event)),
                Err(error) => return error,
            }
        }
    });
    let result = loop {
        tokio::select! {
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

async fn write(writer: &mut OwnedWriteHalf, message: &CoreToSpeech) -> Result<(), DomainError> {
    let frame = wire::encode(message).map_err(|e| DomainError::invalid(e.to_string()))?;
    writer
        .write_all(&frame)
        .await
        .map_err(|e| DomainError::unavailable(format!("write failed: {e}")))
}

async fn read(reader: &mut OwnedReadHalf) -> Result<SpeechToCore, DomainError> {
    let mut header = [0u8; HEADER_LEN];
    reader
        .read_exact(&mut header)
        .await
        .map_err(|e| DomainError::unavailable(format!("read failed: {e}")))?;
    let len = wire::body_len(header).map_err(|e| DomainError::invalid(e.to_string()))?;
    let mut body = vec![0u8; len];
    reader
        .read_exact(&mut body)
        .await
        .map_err(|e| DomainError::unavailable(format!("read failed: {e}")))?;
    wire::decode(&body).map_err(|e| DomainError::invalid(e.to_string()))
}
