//! Speaking replies: synthesis requests clause by clause, playback in order,
//! ducking the music meanwhile, and barge-in.

use super::Room;
use super::clauses::clauses;
use super::inputs;
use serenity::all::{CreateAllowedMentions, CreateMessage, UserId};
use sintra_shared::Locale;
use sintra_voice::domain::speech::{CoreToSpeech, SynthesisId};
use sintra_voice::next_id;
use songbird::tracks::{Track, TrackHandle};
use songbird::{Event, EventContext, EventHandler, TrackEvent};
use std::collections::VecDeque;
use std::sync::Weak;
use std::time::{Duration, Instant};

/// Time the engine gets for a reply before its first clause, on top of
/// [`PER_CHAR`]: a cold model load on the Pi takes several seconds.
const GRACE: Duration = Duration::from_secs(20);
/// Synthesis time allowed per character. Piper on a Cortex-A72 speaks a
/// character in well under this; the bound only matters when the engine died.
const PER_CHAR: Duration = Duration::from_millis(60);

/// One clause on its way to the speaker.
struct Utterance {
    id: SynthesisId,
    pcm: Vec<i16>,
    /// The voice's native rate, from the engine's first chunk.
    sample_rate: u32,
    done: bool,
    /// When the clause is given up on if the engine has not finished it.
    /// Clauses are synthesized in order, so each deadline includes the
    /// time of the clauses before it.
    deadline: Instant,
}

/// Speech state of a room.
#[derive(Default)]
pub(super) struct Tts {
    pending: VecDeque<Utterance>,
    playing: Option<TrackHandle>,
    /// Discord user the speech answers; talking over it interrupts it.
    answering: Option<u64>,
}

impl Tts {
    /// Marks unfinished clauses done with the audio they have, so playback
    /// moves on; returns their ids for cancelling. `due` limits it to
    /// clauses past their deadline at that instant.
    fn give_up(&mut self, due: Option<Instant>) -> Vec<SynthesisId> {
        self.pending
            .iter_mut()
            .filter(|u| !u.done && due.is_none_or(|now| u.deadline <= now))
            .map(|u| {
                u.done = true;
                u.id
            })
            .collect()
    }
}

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
    fn tts(&self) -> std::sync::MutexGuard<'_, Tts> {
        self.tts.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// The user being answered while speech is queued or playing.
    pub(super) fn answering(&self) -> Option<u64> {
        let tts = self.tts();
        let active = tts.playing.is_some() || !tts.pending.is_empty();
        tts.answering.filter(|_| active)
    }

    /// Speaks `text` in the channel. Without a speech engine the reply goes
    /// to `to` by direct message: never to the voice channel's chat, which
    /// people outside the audience the ACL checked can read.
    pub async fn say(&self, text: &str, locale: Locale, to: Option<u64>) {
        let parts = clauses(text);
        if parts.is_empty() {
            return;
        }
        self.tts().answering = to;
        let style = self.voice_style(locale, to).await;
        let mut deadline = Instant::now() + GRACE;
        for part in parts {
            let id = next_id();
            deadline += PER_CHAR * part.chars().count() as u32;
            self.tts().pending.push_back(Utterance {
                id,
                pcm: Vec::new(),
                sample_rate: 0,
                done: false,
                deadline,
            });
            let request = CoreToSpeech::Synthesize {
                id,
                locale,
                text: part,
                voice: style.voice.clone(),
                speed: style.speed,
            };
            if let Err(error) = self.settings.speech.send(request).await {
                tracing::info!(guild = %self.guild, error = %error.message(), "speech unavailable; sending the reply privately");
                let queued = self.tts().give_up(None);
                self.cancel(queued).await;
                self.tts().pending.retain(|u| !u.pcm.is_empty());
                self.pump().await;
                self.send_privately(text, to).await;
                return;
            }
        }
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
    async fn pump(&self) {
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
                return;
            };
            if utterance.pcm.is_empty() || utterance.sample_rate == 0 {
                continue;
            }
            self.duck(true).await;
            let input = inputs::speech(&utterance.pcm, utterance.sample_rate);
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
    async fn send_privately(&self, text: &str, to: Option<u64>) {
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

#[cfg(test)]
mod tests {
    use super::{Tts, Utterance};
    use std::time::{Duration, Instant};

    fn clause(id: u64, deadline: Instant) -> Utterance {
        Utterance {
            id,
            pcm: Vec::new(),
            sample_rate: 0,
            done: false,
            deadline,
        }
    }

    /// A clause the engine never answers must not block the queue forever.
    #[test]
    fn stale_clauses_are_given_up_and_later_ones_kept() {
        let now = Instant::now();
        let mut tts = Tts::default();
        tts.pending.push_back(clause(1, now));
        tts.pending
            .push_back(clause(2, now + Duration::from_secs(30)));
        assert_eq!(tts.give_up(Some(now)), [1]);
        assert!(tts.pending[0].done && !tts.pending[1].done);
        assert_eq!(tts.give_up(None), [2], "after a reconnect, everything");
    }
}
