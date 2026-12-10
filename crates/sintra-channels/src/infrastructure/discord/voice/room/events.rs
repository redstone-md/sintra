//! Events from the speech engine for this room's streams and requests.

use super::Room;
use sintra_voice::domain::speech::SpeechToCore;
use std::sync::Weak;
use std::time::{Duration, Instant};
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

/// How often unanswered synthesis requests are checked for their deadline.
const EXPIRY_CHECK: Duration = Duration::from_secs(1);

/// Reads engine events until the room is gone. Each room sees every event
/// and acts only on ids it allocated. The same task gives up on synthesis
/// the engine will never answer, so a dead engine cannot leave the room's
/// speech queue stuck and the music ducked.
pub(super) fn spawn(
    room: Weak<Room>,
    mut events: broadcast::Receiver<SpeechToCore>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut expiry = tokio::time::interval(EXPIRY_CHECK);
        expiry.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            let received = tokio::select! {
                received = events.recv() => received,
                _ = expiry.tick() => {
                    let Some(room) = room.upgrade() else {
                        return;
                    };
                    room.abandon_synthesis(true).await;
                    room.expire_chat().await;
                    continue;
                }
            };
            let Some(room) = room.upgrade() else {
                return;
            };
            match received {
                Ok(event) => room.on_engine(event).await,
                Err(RecvError::Lagged(missed)) => {
                    // A lost `Speech { last }` would keep its clause pending.
                    tracing::warn!(missed, "voice room fell behind the speech engine");
                    room.abandon_synthesis(false).await;
                }
                Err(RecvError::Closed) => return,
            }
        }
    })
}

impl Room {
    async fn on_engine(&self, event: SpeechToCore) {
        match event {
            SpeechToCore::Speech {
                id,
                pcm,
                sample_rate,
                last,
            } => self.on_speech(id, pcm, sample_rate, last).await,
            SpeechToCore::Final {
                stream,
                text,
                locale,
                info,
            } => self.on_final(stream, text, locale, info).await,
            SpeechToCore::Wake { stream, .. } => self.arm(stream),
            SpeechToCore::Activity {
                stream,
                speaking: true,
            } => {
                // The engine's VAD fires on any speech, so only the person
                // answered stops audible speech this way.
                let speaker = self.speakers().by_stream(stream).map(|(user, _)| user);
                if let Some(user) = speaker.filter(|u| Some(*u) == self.speaking_to()) {
                    tracing::debug!(guild = %self.guild, "barge-in reported by the engine");
                    self.interrupt(user).await;
                }
            }
            // A failed clause is finished with what it has, so the clauses
            // after it still play instead of waiting forever.
            SpeechToCore::Error {
                id: Some(id),
                message,
                ..
            } if self.owns_synthesis(id) => {
                tracing::warn!(guild = %self.guild, %message, "speech synthesis failed");
                self.on_speech(id, Vec::new(), 0, true).await;
            }
            // A refused or lost stream: stop sending its audio and ask for
            // a new one later, instead of a warning for every frame.
            SpeechToCore::Error {
                stream: Some(stream),
                id: None,
                message,
            } => {
                let first = self
                    .speakers()
                    .by_stream(stream)
                    .is_some_and(|(_, speaker)| speaker.fail(Instant::now()));
                if first {
                    tracing::warn!(guild = %self.guild, %message, "speech recognition failed; retrying later");
                }
            }
            SpeechToCore::Dropped { stream, frames } => {
                if self.speakers().by_stream(stream).is_some() {
                    tracing::warn!(guild = %self.guild, frames, "speech engine dropped audio");
                }
            }
            SpeechToCore::Error { .. }
            | SpeechToCore::Activity { .. }
            | SpeechToCore::Partial { .. }
            | SpeechToCore::Health { .. } => {}
            // A (re)connection: requests sent before it are lost.
            SpeechToCore::Ready { .. } => self.abandon_synthesis(false).await,
        }
    }
}
