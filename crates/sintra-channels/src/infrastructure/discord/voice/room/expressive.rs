//! Speaking a clause with expressive tags: its words in the voicing the
//! tags ask for, sound effects and pauses in between, all in one queue.

use super::Room;
use super::stream::ReplyState;
use sintra_shared::{DomainError, Locale};
use sintra_voice::{Clip, Cue, Markup, VoiceStyle, next_id};
use std::sync::Arc;
use std::time::Instant;

impl Room {
    /// Queues the cues of one clause; `markup` carries the mood over from
    /// the clauses before it. Fails like [`Room::speak_clause`] when the
    /// engine cannot be reached.
    pub(super) async fn speak_marked(
        &self,
        clause: &str,
        markup: &mut Markup,
        locale: Locale,
        style: &VoiceStyle,
        (to, reply): (Option<u64>, Option<Arc<ReplyState>>),
    ) -> Result<(), DomainError> {
        for cue in markup.read(clause) {
            let clip = match cue {
                Cue::Say { text, prosody } => {
                    let words = (text.as_str(), prosody);
                    self.speak_clause(words, locale, style, to, reply.clone())
                        .await?;
                    continue;
                }
                Cue::Sound(name) => match self.settings.sounds.clip(&name).await {
                    Some(clip) => clip,
                    None => {
                        tracing::info!(guild = %self.guild, sound = %name, "no such sound; skipping");
                        continue;
                    }
                },
                Cue::Pause(length) => Clip::silence(length),
            };
            {
                let mut tts = self.tts();
                tts.answering = to;
                tts.push_ready(next_id(), clip, Instant::now());
            }
            self.pump().await;
        }
        Ok(())
    }
}
