//! Client of the `sintra-speech` process over its Unix socket or TCP.

use super::connection::{self, Shared};
use super::process::SpeechProcess;
use crate::domain::speech::{CoreToSpeech, EVENT_BUFFER, SpeechPort, SpeechToCore};
use async_trait::async_trait;
use sintra_shared::DomainError;
use sintra_speech_protocol::Endpoint;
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
    /// The engine child this client keeps alive, when the core started it.
    _process: Option<SpeechProcess>,
}

impl SocketSpeech {
    /// Starts connecting to `endpoint` in the background. Must be called
    /// inside a Tokio runtime.
    pub fn connect(endpoint: Endpoint) -> Self {
        let shared = Arc::new(Shared {
            endpoint,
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
            _process: None,
        }
    }

    /// Ties a supervised engine to this client: both live and die together.
    pub fn supervising(mut self, process: SpeechProcess) -> Self {
        self._process = Some(process);
        self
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
    use sintra_speech_protocol::{
        Endpoint, PROTOCOL_VERSION, ReadHalf, TranscriptInfo, read_frame, write_frame,
    };
    use std::time::Duration;

    async fn recv(reader: &mut ReadHalf) -> CoreToSpeech {
        read_frame(reader).await.unwrap().unwrap()
    }

    #[tokio::test]
    async fn handshake_replays_open_streams_and_forwards_events() {
        let dir = tempfile::tempdir().unwrap();
        let endpoint = Endpoint::Unix(dir.path().join("speech.sock"));
        let listener = endpoint.bind().await.unwrap();
        let client = SocketSpeech::connect(endpoint);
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
        let (mut reader, mut writer, _) = listener.accept().await.unwrap();
        assert!(matches!(
            recv(&mut reader).await,
            CoreToSpeech::Hello {
                version: PROTOCOL_VERSION,
                ..
            }
        ));
        let ready = SpeechToCore::Ready {
            version: PROTOCOL_VERSION,
            server: "test".into(),
            stt: vec![Locale::Ru],
            tts: vec![Locale::Ru],
        };
        write_frame(&mut writer, &ready).await.unwrap();
        assert_eq!(recv(&mut reader).await, open);
        // Each connection is announced to subscribers with the engine's Ready.
        let announced = tokio::time::timeout(Duration::from_secs(5), events.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(announced, ready);
        let heard = SpeechToCore::Final {
            stream: 3,
            text: "синтра стоп".into(),
            locale: Locale::Ru,
            info: TranscriptInfo {
                start_ms: 0,
                end_ms: 900,
                decode_ms: 40,
                confidence: 0.9,
            },
        };
        write_frame(&mut writer, &heard).await.unwrap();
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
            recv(&mut reader).await,
            CoreToSpeech::Audio { stream: 3, .. }
        ));
    }
}
