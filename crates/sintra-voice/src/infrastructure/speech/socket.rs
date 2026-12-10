//! Client of the `sintra-speech` process over its Unix socket or TCP.

use super::connection::{self, Shared};
use super::process::{SpeechCommand, SpeechProcess};
use crate::domain::speech::{CoreToSpeech, EVENT_BUFFER, SpeechLink, SpeechPort, SpeechToCore};
use async_trait::async_trait;
use sintra_shared::DomainError;
use sintra_speech_protocol::Endpoint;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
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
    /// How to start the engine, until [`SpeechPort::start`] does.
    command: Mutex<Option<SpeechCommand>>,
    /// The engine child this client keeps alive, once the core started it.
    process: Mutex<Option<SpeechProcess>>,
}

impl SocketSpeech {
    /// Starts connecting to `endpoint` in the background. Must be called
    /// inside a Tokio runtime.
    pub fn connect(endpoint: Endpoint) -> Self {
        let shared = Arc::new(Shared::new(endpoint, broadcast::channel(EVENT_BUFFER).0));
        let (outbox, queued) = mpsc::channel(OUTBOX);
        let task = tokio::spawn(connection::run(shared.clone(), queued));
        Self {
            shared,
            outbox,
            task,
            command: Mutex::new(None),
            process: Mutex::new(None),
        }
    }

    /// Lets this client start and supervise the engine with `command` on
    /// [`SpeechPort::start`]; both then live and die together.
    pub fn supervising(self, command: SpeechCommand) -> Self {
        *self.command.lock().unwrap_or_else(|p| p.into_inner()) = Some(command);
        self
    }

    /// Warns once per outage that audio is arriving for an engine that is
    /// not connected, with the reason the last attempt failed.
    fn warn_offline(&self) {
        if self.shared.warned.swap(true, Ordering::SeqCst) {
            return;
        }
        let supervised = self
            .process
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .is_some();
        let error = self
            .shared
            .last_error()
            .unwrap_or_else(|| "still connecting".to_owned());
        tracing::warn!(
            endpoint = %self.shared.endpoint,
            supervised,
            %error,
            "speech engine is not connected: voice is not recognized"
        );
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
            if matches!(message, CoreToSpeech::Audio { .. }) {
                self.warn_offline();
            }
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

    fn start(&self) {
        let Some(command) = self
            .command
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .take()
        else {
            return;
        };
        *self.process.lock().unwrap_or_else(|p| p.into_inner()) =
            Some(SpeechProcess::spawn(command));
    }

    fn link(&self) -> SpeechLink {
        if self.is_connected() {
            SpeechLink::Connected
        } else if self.shared.last_error().is_some() {
            SpeechLink::Unreachable
        } else {
            SpeechLink::Connecting
        }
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

    /// Regression: the engine used to be started only when Discord was
    /// enabled at launch, so enabling it later from the dashboard left voice
    /// without an engine and nothing in the log. It now starts on demand.
    #[tokio::test]
    async fn the_engine_starts_on_demand_and_reports_its_link() {
        use crate::domain::speech::SpeechLink;
        use crate::infrastructure::speech::SpeechCommand;
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("runs.log");
        let script = dir.path().join("fake-speech");
        std::fs::write(
            &script,
            format!("#!/bin/sh\necho run >> {}\n", log.display()),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let socket = dir.path().join("speech.sock");
        let client =
            SocketSpeech::connect(Endpoint::Unix(socket.clone())).supervising(SpeechCommand {
                binary: script,
                config: dir.path().join("sintra.toml"),
                socket,
            });
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(!log.exists(), "started before anyone asked");
        assert_eq!(client.link(), SpeechLink::Unreachable);
        client.start();
        client.start();
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "run\n");
    }
}
