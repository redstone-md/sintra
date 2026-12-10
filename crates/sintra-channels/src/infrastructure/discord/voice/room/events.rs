//! Events from the speech engine for this room's streams and requests.

use super::Room;
use sintra_voice::domain::speech::SpeechToCore;
use std::sync::Weak;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

/// Reads engine events until the room is gone. Each room sees every event
/// and acts only on ids it allocated.
pub(super) fn spawn(
    room: Weak<Room>,
    mut events: broadcast::Receiver<SpeechToCore>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            let event = match events.recv().await {
                Ok(event) => event,
                Err(RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "voice room fell behind the speech engine");
                    continue;
                }
                Err(RecvError::Closed) => return,
            };
            let Some(room) = room.upgrade() else {
                return;
            };
            room.on_engine(event).await;
        }
    })
}

impl Room {
    async fn on_engine(&self, event: SpeechToCore) {
        match event {
            SpeechToCore::Speech { id, pcm, last } => self.on_speech(id, pcm, last).await,
            SpeechToCore::Final {
                stream,
                text,
                locale,
            } => self.on_final(stream, text, locale).await,
            SpeechToCore::Wake { stream, .. } => self.arm(stream),
            SpeechToCore::Activity {
                stream,
                speaking: true,
            } => {
                let speaker = self.speakers().by_stream(stream).map(|(user, _)| user);
                if speaker.is_some() && speaker == self.answering() {
                    tracing::debug!(guild = %self.guild, "barge-in reported by the engine");
                    self.stop_speaking().await;
                }
            }
            SpeechToCore::Error { message } => {
                tracing::warn!(%message, "speech engine error");
            }
            SpeechToCore::Activity { .. }
            | SpeechToCore::Partial { .. }
            | SpeechToCore::Ready { .. } => {}
        }
    }
}
