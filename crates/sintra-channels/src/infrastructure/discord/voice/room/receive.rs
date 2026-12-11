//! Songbird's receive events: speaking state, 20 ms ticks of decoded audio
//! and departures, turned into speech engine streams.

use super::Room;
use super::speakers::Speaker;
use sintra_voice::domain::speech::{CoreToSpeech, ListenOptions, StreamId};
use sintra_voice::next_id;
use songbird::events::context_data::VoiceTick;
use songbird::model::SpeakingState;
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
                    let before = room
                        .speakers()
                        .ssrcs
                        .map(speaking.ssrc, user.0, Instant::now());
                    if let Some(before) = before {
                        tracing::debug!(
                            ssrc = speaking.ssrc,
                            before,
                            user = user.0,
                            "an SSRC changed hands"
                        );
                    }
                }
                if speaking.speaking.contains(SpeakingState::MICROPHONE) {
                    room.watch().announced(speaking.ssrc, Instant::now());
                }
            }
            EventContext::VoiceTick(tick) => room.on_tick(tick).await,
            // Discord replays announcements on every connection, for people
            // talking or not; those are not watched for missing audio.
            EventContext::DriverConnect(connect) | EventContext::DriverReconnect(connect) => {
                let now = Instant::now();
                room.speakers().ssrcs.connected(connect.server, now);
                room.watch().connected(now);
            }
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
    /// tail for those who just stopped, and barge-in on the reply.
    async fn on_tick(&self, tick: &VoiceTick) {
        let now = Instant::now();
        let mut outgoing = Vec::new();
        let mut barge = None;
        let mut talking = Vec::new();
        for (ssrc, data) in &tick.speaking {
            let Some(pcm) = &data.decoded_voice else {
                self.watch().counts.undecoded += 1;
                continue;
            };
            self.watch().decoded(*ssrc);
            // Without a fresh announcement the voice is held, never guessed.
            let Some(user) = self.speakers().ssrcs.user_of(*ssrc) else {
                self.speakers().ssrcs.hold(*ssrc, pcm, now);
                if self.watch().unmapped(*ssrc) {
                    tracing::warn!(guild = %self.guild, ssrc, "voice from an SSRC Discord never mapped to a user; it is not recognized");
                }
                continue;
            };
            self.record_voice(user, pcm);
            talking.push(user);
            if self.speakers().get_mut(user).is_none() {
                self.admit(user, now, &mut outgoing);
            }
            let mut speakers = self.speakers();
            let Some(wants_stream) = speakers.get_mut(user).map(|s| s.wants_stream(now)) else {
                continue;
            };
            // A stream closed for silence, or refused by the engine a while
            // ago, is asked for again under a new id.
            if wants_stream {
                let stream = next_id();
                if let Some(old) = speakers.restream(user, stream, now) {
                    outgoing.push(CoreToSpeech::Close { stream: old });
                }
                outgoing.push(self.open_message(user, stream));
            }
            let held = speakers.ssrcs.release(*ssrc, now);
            let Some(speaker) = speakers.get_mut(user) else {
                continue;
            };
            let stream = speaker.stream;
            for packet in held.iter().map(Vec::as_slice).chain([pcm.as_slice()]) {
                let (frames, loud) = speaker.hear(packet, now);
                if loud {
                    barge = barge.or(Some(user));
                }
                outgoing.extend(
                    frames
                        .into_iter()
                        .map(|pcm| CoreToSpeech::Audio { stream, pcm }),
                );
            }
        }
        {
            let mut speakers = self.speakers();
            for speaker in speakers.others(&talking) {
                if let Some(pcm) = speaker.quiet(now) {
                    outgoing.push(CoreToSpeech::Audio {
                        stream: speaker.stream,
                        pcm,
                    });
                } else if speaker.idle(now) {
                    outgoing.push(CoreToSpeech::Close {
                        stream: speaker.stream,
                    });
                }
            }
        }
        let (mut frames, mut dropped) = (0, 0);
        for message in outgoing {
            let audio = matches!(message, CoreToSpeech::Audio { .. });
            // Audio is dropped while the engine is away; nothing to retry.
            let sent = self.settings.speech.send(message).await.is_ok();
            if audio {
                *if sent { &mut frames } else { &mut dropped } += 1;
            }
        }
        if frames + dropped > 0 {
            let mut watch = self.watch();
            watch.counts.frames += frames;
            watch.counts.dropped += dropped;
        }
        // Loudness alone only marks a candidate: the reply stops once the
        // recognizer hears words from them (`on_partial`).
        if let Some(user) = barge.filter(|user| self.may_interrupt(*user)) {
            self.loud(user, now);
        }
    }

    /// Starts tracking a new speaker; listed people get an engine stream.
    fn admit(&self, user: u64, now: Instant, outgoing: &mut Vec<CoreToSpeech>) {
        let sender = user.to_string();
        let allowed = self.live.sink.knows(&self.live.channel, &sender);
        let stream = next_id();
        tracing::debug!(user, allowed, stream, "voice speaker admitted");
        {
            let mut watch = self.watch();
            *if allowed {
                &mut watch.counts.admitted
            } else {
                &mut watch.counts.ignored
            } += 1;
        }
        if allowed {
            tracing::info!(account = %format!("{}:{sender}", self.live.channel), "listening to a voice speaker");
            outgoing.push(self.open_message(user, stream));
        } else {
            // Logged once per speaker and room, by account only.
            tracing::info!(account = %format!("{}:{sender}", self.live.channel), "ignoring a voice speaker acl.toml does not list");
        }
        let tail = self.settings.silence_tail;
        let barge_ticks = self.settings.conversation.barge_ticks();
        self.speakers().insert(
            user,
            Speaker::new(stream, allowed, tail, now).with_barge_ticks(barge_ticks),
        );
    }

    /// The `Open` for a listed speaker's stream.
    fn open_message(&self, user: u64, stream: StreamId) -> CoreToSpeech {
        let modes = self.settings.router.modes();
        CoreToSpeech::Open {
            stream,
            locale: self.live.sink.locale(&self.live.channel, &user.to_string()),
            listen: ListenOptions {
                wake_word: modes.wake,
                transcribe: true,
            },
        }
    }
}
