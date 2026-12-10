//! Serves the speech protocol: one task per connection, one blocking thread
//! per input stream, one synthesis thread per connection.
//!
//! Backpressure: each stream has a queue of two seconds of frames. When it is
//! full the frame is dropped and the core is told with `Dropped`, because late
//! audio is worth less than current audio and blocking the socket would stall
//! every other speaker on the connection. Outgoing messages go through one
//! bounded queue, so a core that stops reading slows the workers instead of
//! growing memory.

use crate::application::engines::Engines;
use crate::application::listener::Listener;
use crate::application::synthesis::SynthesisQueue;
use sintra_shared::Locale;
use sintra_speech_protocol::{
    CoreToSpeech, EndpointListener, PROTOCOL_VERSION, ReadHalf, SpeechToCore, StreamId, WriteHalf,
    read_frame, write_frame,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::mpsc;

/// Frames queued per stream: two seconds of 20 ms frames.
const STREAM_QUEUE: usize = 100;
/// Outgoing messages queued per connection.
const OUT_QUEUE: usize = 256;

enum Input {
    Audio(Vec<i16>),
    Locale(Locale),
}

struct StreamHandle {
    input: mpsc::Sender<Input>,
    dropped: u32,
}

/// The speech server.
pub struct SpeechServer {
    engines: Arc<Engines>,
    started: Instant,
}

impl SpeechServer {
    /// A server over loaded engines.
    pub fn new(engines: Arc<Engines>) -> Arc<Self> {
        Arc::new(Self {
            engines,
            started: Instant::now(),
        })
    }

    /// Accepts connections until the listener fails.
    pub async fn serve(self: Arc<Self>, listener: EndpointListener) -> std::io::Result<()> {
        loop {
            let (reader, writer, peer) = listener.accept().await?;
            let server = self.clone();
            tokio::spawn(async move {
                tracing::info!(%peer, "speech client connected");
                if let Err(e) = server.handle(reader, writer).await {
                    tracing::warn!(%peer, error = %e, "speech connection ended with an error");
                } else {
                    tracing::info!(%peer, "speech client disconnected");
                }
            });
        }
    }

    /// Runs one connection until the peer disconnects.
    pub async fn handle(&self, mut reader: ReadHalf, mut writer: WriteHalf) -> anyhow::Result<()> {
        let (out, mut out_rx) = mpsc::channel::<SpeechToCore>(OUT_QUEUE);
        let writer_task = tokio::spawn(async move {
            while let Some(message) = out_rx.recv().await {
                write_frame(&mut writer, &message).await?;
            }
            Ok::<_, sintra_speech_protocol::FrameError>(())
        });
        match read_frame::<_, CoreToSpeech>(&mut reader).await? {
            Some(CoreToSpeech::Hello { version, client }) if version == PROTOCOL_VERSION => {
                tracing::info!(%client, "speech handshake");
                out.send(self.ready()).await?;
            }
            Some(CoreToSpeech::Hello { version, .. }) => {
                let message =
                    format!("protocol {version} is not supported; this is {PROTOCOL_VERSION}");
                out.send(error(None, message)).await?;
                drop(out);
                writer_task.await??;
                return Ok(());
            }
            _ => anyhow::bail!("the first message must be Hello"),
        }
        let synthesis = SynthesisQueue::start(self.engines.clone(), out.clone());
        let mut streams: HashMap<StreamId, StreamHandle> = HashMap::new();
        while let Some(message) = read_frame::<_, CoreToSpeech>(&mut reader).await? {
            match message {
                CoreToSpeech::Audio { stream, pcm } => {
                    if let Some(notice) = push(&mut streams, stream, Input::Audio(pcm)) {
                        out.send(notice).await?;
                    }
                }
                CoreToSpeech::Open {
                    stream,
                    locale,
                    listen,
                } => {
                    if let Err(message) =
                        self.open(&mut streams, stream, locale, listen.transcribe, &out)
                    {
                        out.send(error(Some(stream), message)).await?;
                    }
                }
                CoreToSpeech::SetLocale { stream, locale } => {
                    if let Some(notice) = push(&mut streams, stream, Input::Locale(locale)) {
                        out.send(notice).await?;
                    }
                }
                CoreToSpeech::Close { stream } => {
                    // Dropping the sender lets the worker finish the turn and exit.
                    streams.remove(&stream);
                }
                CoreToSpeech::Synthesize { id, locale, text } => {
                    if let Err(message) = synthesis.submit(id, locale, text) {
                        out.send(SpeechToCore::Error {
                            stream: None,
                            id: Some(id),
                            message,
                        })
                        .await?;
                    }
                }
                CoreToSpeech::Cancel { id } => synthesis.cancel(id),
                CoreToSpeech::Health => {
                    out.send(SpeechToCore::Health {
                        streams: streams.len() as u32,
                        uptime_secs: self.started.elapsed().as_secs(),
                    })
                    .await?;
                }
                CoreToSpeech::Hello { .. } => {
                    out.send(error(None, "Hello was already received".into()))
                        .await?;
                }
            }
        }
        drop(streams);
        drop(synthesis);
        drop(out);
        // The workers hold clones of the outgoing queue: the writer ends after
        // they have flushed their last events.
        writer_task.await??;
        Ok(())
    }

    fn ready(&self) -> SpeechToCore {
        SpeechToCore::Ready {
            version: PROTOCOL_VERSION,
            server: concat!("sintra-speech/", env!("CARGO_PKG_VERSION")).into(),
            stt: Engines::locales(&self.engines.stt),
            tts: Engines::locales(&self.engines.tts),
        }
    }

    fn open(
        &self,
        streams: &mut HashMap<StreamId, StreamHandle>,
        stream: StreamId,
        locale: Option<Locale>,
        transcribe: bool,
        out: &mpsc::Sender<SpeechToCore>,
    ) -> Result<(), String> {
        if streams.contains_key(&stream) {
            return Err("stream is already open".into());
        }
        if streams.len() >= self.engines.max_streams {
            return Err(format!(
                "at most {} streams per connection",
                self.engines.max_streams
            ));
        }
        let mut listener = Listener::new(stream, self.engines.clone(), locale, transcribe)?;
        let (input, mut rx) = mpsc::channel::<Input>(STREAM_QUEUE);
        let out = out.clone();
        tokio::task::spawn_blocking(move || {
            let mut emit = |event| {
                let _ = out.blocking_send(event);
            };
            while let Some(input) = rx.blocking_recv() {
                match input {
                    Input::Audio(pcm) => listener.push(&pcm, &mut emit),
                    Input::Locale(locale) => listener.set_locale(locale),
                }
            }
            listener.finish(&mut emit);
        });
        streams.insert(stream, StreamHandle { input, dropped: 0 });
        Ok(())
    }
}

/// Queues input for a stream. Returns a message for the core when the stream
/// is unknown or frames had to be dropped.
fn push(
    streams: &mut HashMap<StreamId, StreamHandle>,
    stream: StreamId,
    input: Input,
) -> Option<SpeechToCore> {
    let Some(handle) = streams.get_mut(&stream) else {
        return Some(error(Some(stream), "unknown stream".into()));
    };
    match handle.input.try_send(input) {
        Ok(()) if handle.dropped > 0 => Some(SpeechToCore::Dropped {
            stream,
            frames: std::mem::take(&mut handle.dropped),
        }),
        Ok(()) => None,
        Err(mpsc::error::TrySendError::Full(_)) => {
            handle.dropped += 1;
            None
        }
        Err(mpsc::error::TrySendError::Closed(_)) => {
            streams.remove(&stream);
            Some(error(Some(stream), "stream worker stopped".into()))
        }
    }
}

fn error(stream: Option<StreamId>, message: String) -> SpeechToCore {
    SpeechToCore::Error {
        stream,
        id: None,
        message,
    }
}
