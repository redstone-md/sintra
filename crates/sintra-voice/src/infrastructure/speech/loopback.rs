//! A speech engine stand-in that logs what it gets and answers synthesis with
//! a short tone, so the Discord side can be tested before models are installed.

use crate::domain::speech::{
    CoreToSpeech, EVENT_BUFFER, SAMPLE_RATE, SpeechPort, SpeechToCore, StreamId,
};
use async_trait::async_trait;
use sintra_shared::DomainError;
use std::collections::HashMap;
use std::sync::Mutex;
use tokio::sync::broadcast;

/// Frames between two log lines of one stream: five seconds.
const LOG_EVERY: u64 = 250;

/// Logs streams and frame counts; never transcribes.
pub struct LoopbackSpeech {
    events: broadcast::Sender<SpeechToCore>,
    frames: Mutex<HashMap<StreamId, u64>>,
}

impl Default for LoopbackSpeech {
    fn default() -> Self {
        Self {
            events: broadcast::channel(EVENT_BUFFER).0,
            frames: Mutex::default(),
        }
    }
}

impl LoopbackSpeech {
    fn count(&self, stream: StreamId) {
        let mut frames = self.frames.lock().unwrap_or_else(|p| p.into_inner());
        let seen = frames.entry(stream).or_default();
        *seen += 1;
        if *seen % LOG_EVERY == 1 {
            tracing::debug!(stream, frames = *seen, "loopback speech: audio");
        }
    }
}

/// 200 ms of a quiet 660 Hz tone, the loopback's "speech".
pub fn tone() -> Vec<i16> {
    let rate = SAMPLE_RATE as f32;
    (0..SAMPLE_RATE / 5)
        .map(|n| ((2.0 * std::f32::consts::PI * 660.0 * n as f32 / rate).sin() * 6_000.0) as i16)
        .collect()
}

#[async_trait]
impl SpeechPort for LoopbackSpeech {
    async fn send(&self, message: CoreToSpeech) -> Result<(), DomainError> {
        match message {
            CoreToSpeech::Audio { stream, .. } => self.count(stream),
            CoreToSpeech::Open { stream, locale, .. } => {
                tracing::info!(stream, ?locale, "loopback speech: stream opened");
            }
            CoreToSpeech::Close { stream } => {
                let frames = self
                    .frames
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .remove(&stream)
                    .unwrap_or(0);
                tracing::info!(stream, frames, "loopback speech: stream closed");
            }
            CoreToSpeech::Synthesize { id, text, .. } => {
                tracing::info!(
                    id,
                    chars = text.chars().count(),
                    "loopback speech: synthesize"
                );
                // Nobody listening is fine: the room may have left.
                let _ = self.events.send(SpeechToCore::Speech {
                    id,
                    pcm: tone(),
                    sample_rate: SAMPLE_RATE,
                    last: true,
                });
            }
            CoreToSpeech::Hello { .. }
            | CoreToSpeech::Health
            | CoreToSpeech::Stats
            | CoreToSpeech::SetLocale { .. }
            | CoreToSpeech::Cancel { .. } => {}
        }
        Ok(())
    }

    fn subscribe(&self) -> broadcast::Receiver<SpeechToCore> {
        self.events.subscribe()
    }

    fn link(&self) -> crate::domain::speech::SpeechLink {
        crate::domain::speech::SpeechLink::Loopback
    }
}

#[cfg(test)]
mod tests {
    use super::LoopbackSpeech;
    use crate::domain::speech::{CoreToSpeech, SpeechPort, SpeechToCore};
    use sintra_shared::Locale;

    #[tokio::test]
    async fn synthesis_is_answered_with_a_last_chunk() {
        let speech = LoopbackSpeech::default();
        let mut events = speech.subscribe();
        speech
            .send(CoreToSpeech::Synthesize {
                id: 9,
                locale: Locale::Ru,
                text: "привет".into(),
                voice: None,
                speed: None,
            })
            .await
            .unwrap();
        match events.recv().await.unwrap() {
            SpeechToCore::Speech { id, pcm, last, .. } => {
                assert_eq!(id, 9);
                assert_eq!(pcm.len(), 3200);
                assert!(last);
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}
