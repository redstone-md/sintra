//! Speaking replies: synthesis requests clause by clause, playback in order,
//! ducking the music meanwhile, and barge-in.

use super::Room;
use super::inputs;
use super::speech_queue::Tts;
use super::stream::ReplyState;
use serenity::all::{CreateAllowedMentions, CreateMessage, UserId};
use sintra_recording::LayerKey;
use sintra_shared::DomainError;
use sintra_shared::Locale;
use sintra_voice::domain::speech::{CoreToSpeech, SynthesisId};
use sintra_voice::next_id;
use sintra_voice::{Markup, Prosody, VoiceStyle, clauses, shape, strip_markup};
use songbird::tracks::Track;
use songbird::{Event, EventContext, EventHandler, TrackEvent};
use std::sync::{Arc, Weak};
use std::time::Instant;

/// Plays the next clause when one ends.
struct SpeechEnded(Weak<Room>);

#[async_trait::async_trait]
impl EventHandler for SpeechEnded {
    async fn act(&self, _ctx: &EventContext<'_>) -> Option<Event> {
        if let Some(room) = self.0.upgrade() {
            room.tts().playing = None;
            room.pump().await;
        }
        None
    }
}

impl Room {
    pub(super) fn tts(&self) -> std::sync::MutexGuard<'_, Tts> {
        self.tts.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// The user being answered while speech is queued or playing.
    pub(super) fn speaking_to(&self) -> Option<u64> {
        let tts = self.tts();
        tts.answering.filter(|_| tts.active())
    }

    /// Speaks `text` in the channel. Without a speech engine the reply goes
    /// to `to` by direct message: never to the voice channel's chat, which
    /// people outside the audience the ACL checked can read.
    pub async fn say(&self, text: &str, locale: Locale, to: Option<u64>) {
        let parts = clauses(text);
        if parts.is_empty() {
            return;
        }
        let style = self.voice_style(locale, to).await;
        let mut markup = Markup::default();
        for part in parts {
            let spoken = self.speak_marked(&part, &mut markup, locale, &style, (to, None));
            if spoken.await.is_err() {
                self.send_privately(&strip_markup(text), to).await;
                return;
            }
        }
    }

    /// Queues words for synthesis in the chosen voice, at the speed their
    /// prosody asks for. When the engine cannot be reached the queue is
    /// dropped and the caller sends the text privately.
    pub(super) async fn speak_clause(
        &self,
        (text, prosody): (&str, Prosody),
        locale: Locale,
        style: &VoiceStyle,
        to: Option<u64>,
        reply: Option<Arc<ReplyState>>,
    ) -> Result<(), DomainError> {
        let id = next_id();
        let style = style.expressed(&prosody, self.settings.preferences.default_speed());
        {
            let mut tts = self.tts();
            tts.answering = to;
            tts.push(id, (text, prosody), reply, Instant::now());
        }
        let request = CoreToSpeech::Synthesize {
            id,
            locale,
            text: text.to_owned(),
            voice: style.voice.clone(),
            speed: style.speed,
        };
        let Err(error) = self.settings.speech.send(request).await else {
            return Ok(());
        };
        tracing::info!(guild = %self.guild, error = %error.message(), "speech unavailable; sending the reply privately");
        let queued = self.tts().give_up(None);
        self.cancel(queued).await;
        self.tts().pending.retain(|u| !u.pcm.is_empty());
        self.pump().await;
        Err(error)
    }

    /// Whether a synthesis request is one of this room's.
    pub(super) fn owns_synthesis(&self, id: SynthesisId) -> bool {
        self.tts().pending.iter().any(|u| u.id == id)
    }

    /// Audio from the engine for one of this room's requests.
    pub(super) async fn on_speech(&self, id: SynthesisId, pcm: Vec<i16>, rate: u32, last: bool) {
        {
            let mut tts = self.tts();
            let Some(utterance) = tts.pending.iter_mut().find(|u| u.id == id) else {
                return;
            };
            if rate > 0 {
                utterance.sample_rate = rate;
            }
            utterance.pcm.extend(pcm);
            utterance.done |= last;
        }
        self.pump().await;
    }

    /// Gives up on clauses the engine will never finish: all of them after
    /// a reconnect or lost events (`overdue == false`), else those past
    /// their deadline. Playback then moves on and the music is restored.
    pub(super) async fn abandon_synthesis(&self, overdue: bool) {
        let ids = self.tts().give_up(overdue.then(Instant::now));
        if ids.is_empty() {
            return;
        }
        tracing::warn!(guild = %self.guild, clauses = ids.len(), "speech synthesis gave no answer; skipping");
        self.cancel(ids).await;
        self.pump().await;
    }

    /// Starts the next finished clause if nothing is playing.
    pub(super) async fn pump(&self) {
        loop {
            let next = {
                let mut tts = self.tts();
                if tts.playing.is_some() {
                    return;
                }
                match tts.pending.front() {
                    Some(u) if u.done => tts.pending.pop_front(),
                    Some(_) => return,
                    None => None,
                }
            };
            let Some(utterance) = next else {
                self.duck(false).await;
                self.speech_ended();
                return;
            };
            if utterance.pcm.is_empty() || utterance.sample_rate == 0 {
                continue;
            }
            if let Some(reply) = utterance
                .reply
                .as_ref()
                .filter(|_| !utterance.text.is_empty())
            {
                reply.hear(&utterance.text);
            }
            self.duck(true).await;
            let clip = shape(&utterance.pcm, utterance.sample_rate, &utterance.prosody);
            let layer = if utterance.text.is_empty() {
                LayerKey::Effects
            } else {
                LayerKey::Sintra
            };
            self.record_clip(layer, &clip.pcm, clip.rate);
            let input = inputs::speech(&clip.pcm, clip.rate);
            let track = Track::new(input).volume(1.0);
            let handle = self.call.lock().await.play(track);
            let _ = handle.add_event(Event::Track(TrackEvent::End), SpeechEnded(self.me.clone()));
            let _ = handle.add_event(
                Event::Track(TrackEvent::Error),
                SpeechEnded(self.me.clone()),
            );
            self.tts().playing = Some(handle);
            return;
        }
    }

    /// Stops speech at once and drops queued clauses; used for barge-in.
    pub(super) async fn stop_speaking(&self) {
        let (playing, unfinished) = {
            let mut tts = self.tts();
            tts.answering = None;
            let unfinished = tts.give_up(None);
            tts.pending.clear();
            (tts.playing.take(), unfinished)
        };
        if let Some(handle) = playing {
            let _ = handle.stop();
            self.record_cut();
        }
        self.cancel(unfinished).await;
        self.duck(false).await;
    }

    async fn cancel(&self, ids: Vec<SynthesisId>) {
        for id in ids {
            let _ = self.settings.speech.send(CoreToSpeech::Cancel { id }).await;
        }
    }

    /// Sends a reply that could not be spoken to the person it answers. Only
    /// they get it: they asked, and were part of the audience the ACL checked.
    pub(super) async fn send_privately(&self, text: &str, to: Option<u64>) {
        let Some(user) = to.and_then(std::num::NonZeroU64::new) else {
            tracing::info!(guild = %self.guild, "dropping a reply nobody can be sent privately");
            return;
        };
        let message = CreateMessage::new()
            .content(
                text.chars()
                    .take(crate::DISCORD_MAX_CHARS)
                    .collect::<String>(),
            )
            .allowed_mentions(CreateAllowedMentions::new());
        if let Err(error) = UserId::from(user)
            .direct_message(&self.live.http, message)
            .await
        {
            tracing::info!(guild = %self.guild, %error, "cannot send the reply privately");
        }
    }
}
