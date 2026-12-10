//! Speaking replies: synthesis requests clause by clause, playback in order,
//! ducking the music meanwhile, and barge-in.

use super::Room;
use super::inputs;
use serenity::all::CreateMessage;
use sintra_shared::Locale;
use sintra_voice::domain::speech::{CoreToSpeech, SynthesisId};
use sintra_voice::next_id;
use songbird::tracks::{Track, TrackHandle};
use songbird::{Event, EventContext, EventHandler, TrackEvent};
use std::collections::VecDeque;
use std::sync::Weak;

/// Clauses shorter than this are joined to the next, so synthesis is not
/// started for a lone "Ok.".
const MIN_CLAUSE: usize = 24;

/// One clause on its way to the speaker.
struct Utterance {
    id: SynthesisId,
    pcm: Vec<i16>,
    /// The voice's native rate, from the engine's first chunk.
    sample_rate: u32,
    done: bool,
}

/// Speech state of a room.
#[derive(Default)]
pub(super) struct Tts {
    pending: VecDeque<Utterance>,
    playing: Option<TrackHandle>,
    /// Discord user the speech answers; talking over it interrupts it.
    answering: Option<u64>,
}

/// Splits a reply into clauses at sentence ends and line breaks.
pub(super) fn clauses(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        if matches!(c, '*' | '_' | '`' | '#') {
            continue;
        }
        current.push(c);
        if matches!(c, '.' | '!' | '?' | '…' | '\n') && current.trim().chars().count() >= MIN_CLAUSE
        {
            out.push(current.trim().to_owned());
            current.clear();
        }
    }
    if !current.trim().is_empty() {
        out.push(current.trim().to_owned());
    }
    out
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

    /// Speaks `text` in the channel. Without a speech engine the text is
    /// posted in the voice channel's chat instead.
    pub async fn say(&self, text: &str, locale: Locale, to: Option<u64>) {
        let parts = clauses(text);
        if parts.is_empty() {
            return;
        }
        self.tts().answering = to;
        for part in parts {
            let id = next_id();
            self.tts().pending.push_back(Utterance {
                id,
                pcm: Vec::new(),
                sample_rate: 0,
                done: false,
            });
            let request = CoreToSpeech::Synthesize {
                id,
                locale,
                text: part,
            };
            if let Err(error) = self.settings.speech.send(request).await {
                tracing::info!(guild = %self.guild, error = %error.message(), "speech unavailable; posting the reply as text");
                self.tts().pending.retain(|u| u.done);
                self.post(text).await;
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
        let (playing, pending) = {
            let mut tts = self.tts();
            tts.answering = None;
            (tts.playing.take(), std::mem::take(&mut tts.pending))
        };
        if let Some(handle) = playing {
            let _ = handle.stop();
        }
        for utterance in pending.iter().filter(|u| !u.done) {
            let _ = self
                .settings
                .speech
                .send(CoreToSpeech::Cancel { id: utterance.id })
                .await;
        }
        self.duck(false).await;
    }

    /// Posts text in the voice channel's chat.
    async fn post(&self, text: &str) {
        let message = CreateMessage::new()
            .content(
                text.chars()
                    .take(crate::DISCORD_MAX_CHARS)
                    .collect::<String>(),
            )
            .allowed_mentions(serenity::all::CreateAllowedMentions::new());
        if let Err(error) = self.channel.send_message(&self.live.http, message).await {
            tracing::debug!(guild = %self.guild, %error, "cannot post in the voice channel chat");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::clauses;

    #[test]
    fn replies_split_into_clauses_without_markdown() {
        let parts = clauses("**Привет!** Сегодня в Москве солнечно, плюс двадцать. Хорошего дня!");
        assert_eq!(
            parts,
            [
                "Привет! Сегодня в Москве солнечно, плюс двадцать.",
                "Хорошего дня!"
            ]
        );
        assert!(clauses("  ").is_empty());
    }
}
