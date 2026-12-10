//! Songbird's receive events: speaking state, 20 ms ticks of decoded audio
//! and departures, turned into speech engine streams.

use super::Room;
use super::speakers::Speaker;
use sintra_voice::domain::speech::{CoreToSpeech, ListenOptions};
use sintra_voice::next_id;
use songbird::events::context_data::VoiceTick;
use songbird::{Event, EventContext, EventHandler};
use std::sync::{Arc, Weak};
use std::time::Instant;

/// Forwards a call's receive events to its room while the room lives.
pub(super) struct Receiver {
    room: Weak<Room>,
}

impl Receiver {
    pub fn new(room: &Arc<Room>) -> Self {
        Self {
            room: Arc::downgrade(room),
        }
    }
}

#[async_trait::async_trait]
impl EventHandler for Receiver {
    async fn act(&self, ctx: &EventContext<'_>) -> Option<Event> {
        let Some(room) = self.room.upgrade() else {
            return Some(Event::Cancel);
        };
        match ctx {
            EventContext::SpeakingStateUpdate(speaking) => {
                if let Some(user) = speaking.user_id {
                    room.speakers().map(speaking.ssrc, user.0);
                }
            }
            EventContext::VoiceTick(tick) => room.on_tick(tick).await,
            EventContext::ClientDisconnect(gone) => {
                let stream = room.speakers().remove(gone.user_id.0);
                if let Some(stream) = stream {
                    let _ = room
                        .settings
                        .speech
                        .send(CoreToSpeech::Close { stream })
                        .await;
                }
            }
            _ => {}
        }
        None
    }
}

impl Room {
    /// One 20 ms tick: audio of listed speakers to the engine, a silence
    /// tail for those who just stopped, and barge-in on the person being
    /// answered.
    async fn on_tick(&self, tick: &VoiceTick) {
        let now = Instant::now();
        let answering = self.answering();
        let mut outgoing = Vec::new();
        let mut barge = false;
        let mut talking = Vec::new();
        for (ssrc, data) in &tick.speaking {
            let (Some(user), Some(pcm)) = (self.speakers().user_of(*ssrc), &data.decoded_voice)
            else {
                continue;
            };
            talking.push(user);
            if self.speakers().get_mut(user).is_none() {
                self.admit(user, &mut outgoing);
            }
            let mut speakers = self.speakers();
            let Some(speaker) = speakers.get_mut(user) else {
                continue;
            };
            let (frames, loud) = speaker.hear(pcm, now);
            barge |= loud && answering == Some(user);
            let stream = speaker.stream;
            outgoing.extend(
                frames
                    .into_iter()
                    .map(|pcm| CoreToSpeech::Audio { stream, pcm }),
            );
        }
        {
            let mut speakers = self.speakers();
            for speaker in speakers.others(&talking) {
                if let Some(pcm) = speaker.quiet(now) {
                    outgoing.push(CoreToSpeech::Audio {
                        stream: speaker.stream,
                        pcm,
                    });
                }
            }
        }
        for message in outgoing {
            // Audio is dropped while the engine is away; nothing to retry.
            let _ = self.settings.speech.send(message).await;
        }
        if barge {
            tracing::debug!(guild = %self.guild, "barge-in: the speaker talked over the reply");
            self.stop_speaking().await;
        }
    }

    /// Starts tracking a new speaker; listed people get an engine stream.
    fn admit(&self, user: u64, outgoing: &mut Vec<CoreToSpeech>) {
        let sender = user.to_string();
        let allowed = self.live.sink.knows(&self.live.channel, &sender);
        let stream = next_id();
        if allowed {
            let modes = self.settings.router.modes();
            outgoing.push(CoreToSpeech::Open {
                stream,
                locale: self.live.sink.locale(&self.live.channel, &sender),
                listen: ListenOptions {
                    wake_word: modes.wake,
                    transcribe: true,
                },
            });
        } else {
            // Logged once per speaker and room, by account only.
            tracing::info!(account = %format!("{}:{sender}", self.live.channel), "ignoring a voice speaker acl.toml does not list");
        }
        self.speakers().insert(user, Speaker::new(stream, allowed));
    }
}
