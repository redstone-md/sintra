//! Client of the `sintra-speech` process over its Unix socket.

use super::connection::{self, Shared};
use crate::domain::speech::{CoreToSpeech, EVENT_BUFFER, SpeechPort, SpeechToCore};
use async_trait::async_trait;
use sintra_shared::DomainError;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::{broadcast, mpsc};
use tokio::task::JoinHandle;

/// Messages queued for the socket: about a second of audio from a few speakers.
const OUTBOX: usize = 256;

/// Talks to `sintra-speech` and reconnects when it restarts.
pub struct SocketSpeech {
    shared: Arc<Shared>,
    outbox: mpsc::Sender<CoreToSpeech>,
    task: JoinHandle<()>,
}

impl SocketSpeech {
    /// Starts connecting to the socket at `path` in the background. Must be
    /// called inside a Tokio runtime.
    pub fn connect(path: PathBuf) -> Self {
        let shared = Arc::new(Shared {
            path,
            events: broadcast::channel(EVENT_BUFFER).0,
            open: Default::default(),
            connected: Default::default(),
        });
        let (outbox, queued) = mpsc::channel(OUTBOX);
        let task = tokio::spawn(connection::run(shared.clone(), queued));
        Self {
            shared,
            outbox,
            task,
        }
    }

    /// Whether the engine answered the handshake and the socket is up.
    pub fn is_connected(&self) -> bool {
        self.shared.connected.load(Ordering::SeqCst)
    }
}

impl Drop for SocketSpeech {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn offline() -> DomainError {
    DomainError::unavailable("the speech engine is not connected")
}

#[async_trait]
impl SpeechPort for SocketSpeech {
    async fn send(&self, message: CoreToSpeech) -> Result<(), DomainError> {
        // Stream state is kept even while offline, so a later connection
        // starts with every live stream open.
        {
            let mut open = self.shared.open.lock().unwrap_or_else(|p| p.into_inner());
            match &message {
                CoreToSpeech::Open { stream, .. } => {
                    open.insert(*stream, message.clone());
                }
                CoreToSpeech::Close { stream } => {
                    open.remove(stream);
                }
                _ => {}
            }
        }
        if !self.is_connected() {
            return match message {
                CoreToSpeech::Open { .. } | CoreToSpeech::Close { .. } => Ok(()),
                _ => Err(offline()),
            };
        }
        match message {
            // Audio is dropped rather than queued when the socket lags: a late
            // frame is worth less than a fresh one.
            CoreToSpeech::Audio { .. } => self.outbox.try_send(message).map_err(|e| match e {
                TrySendError::Full(_) => DomainError::unavailable("the speech engine lags"),
                TrySendError::Closed(_) => offline(),
            }),
            other => self.outbox.send(other).await.map_err(|_| offline()),
        }
    }

    fn subscribe(&self) -> broadcast::Receiver<SpeechToCore> {
        self.shared.events.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use super::SocketSpeech;
    use crate::domain::speech::{CoreToSpeech, ListenOptions, SpeechPort, SpeechToCore};
    use sintra_shared::Locale;
    use sintra_speech_protocol::PROTOCOL_VERSION;
    use sintra_speech_protocol::wire::{self, HEADER_LEN};
    use std::time::Duration;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{UnixListener, UnixStream};

    async fn recv(stream: &mut UnixStream) -> CoreToSpeech {
        let mut header = [0u8; HEADER_LEN];
        stream.read_exact(&mut header).await.unwrap();
        let mut body = vec![0u8; wire::body_len(header).unwrap()];
        stream.read_exact(&mut body).await.unwrap();
        wire::decode(&body).unwrap()
    }

    #[tokio::test]
    async fn handshake_replays_open_streams_and_forwards_events() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("speech.sock");
        let listener = UnixListener::bind(&path).unwrap();
        let client = SocketSpeech::connect(path);
        let mut events = client.subscribe();
        let open = CoreToSpeech::Open {
            stream: 3,
            locale: Some(Locale::Ru),
            listen: ListenOptions {
                wake_word: true,
                transcribe: true,
            },
        };
        // Sent before the engine answers: kept and replayed after the handshake.
        client.send(open.clone()).await.unwrap();
        let (mut server, _) = listener.accept().await.unwrap();
        assert_eq!(
            recv(&mut server).await,
            CoreToSpeech::Hello {
                version: PROTOCOL_VERSION
            }
        );
        let ready = wire::encode(&SpeechToCore::Ready {
            version: PROTOCOL_VERSION,
        })
        .unwrap();
        server.write_all(&ready).await.unwrap();
        assert_eq!(recv(&mut server).await, open);
        let heard = SpeechToCore::Final {
            stream: 3,
            text: "синтра стоп".into(),
            locale: Locale::Ru,
        };
        server
            .write_all(&wire::encode(&heard).unwrap())
            .await
            .unwrap();
        let got = tokio::time::timeout(Duration::from_secs(5), events.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(got, heard);
        assert!(client.is_connected());
        client
            .send(CoreToSpeech::Audio {
                stream: 3,
                pcm: vec![1; 320],
            })
            .await
            .unwrap();
        assert!(matches!(
            recv(&mut server).await,
            CoreToSpeech::Audio { stream: 3, .. }
        ));
    }
}
