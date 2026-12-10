//! Hearing expressive speech without a voice room: marked-up text rendered
//! the way a room plays it, into one recording. Backs
//! `sintra voice-test --say`.

use super::clip::Clip;
use super::shape::shape;
use super::sounds::SoundBank;
use crate::application::audio::{resample, to_f32};
use crate::application::trial::VoiceTrial;
use crate::domain::clauses::clauses;
use crate::domain::expressive::{Cue, Markup, strip};
use crate::domain::voice_choice::VoiceStyle;
use sintra_shared::{DomainError, Locale};
use std::time::Duration;

/// Rate of the rendered recording: Discord's.
pub const RECORDING_RATE: u32 = 48_000;

/// One cue and the audio it became.
#[derive(Debug, Clone)]
pub struct Step {
    /// What the markup asked for.
    pub cue: Cue,
    /// How long it plays.
    pub length: Duration,
    /// Its highest sample as a fraction of full scale.
    pub peak: f32,
}

/// A rendered reply.
#[derive(Debug, Clone)]
pub struct Rendered {
    /// The whole reply at [`RECORDING_RATE`].
    pub clip: Clip,
    /// Each cue in order.
    pub steps: Vec<Step>,
}

/// Renders marked-up replies through a speech engine.
pub struct Audition<'a> {
    trial: &'a VoiceTrial,
    sounds: &'a SoundBank,
    default_speed: f32,
}

impl<'a> Audition<'a> {
    /// An audition over `trial`'s engine; `default_speed` is `[speech] tts_speed`.
    pub fn new(trial: &'a VoiceTrial, sounds: &'a SoundBank, default_speed: f32) -> Self {
        Self {
            trial,
            sounds,
            default_speed,
        }
    }

    /// Plays `text` clause by clause as a voice room would, in `locale` or
    /// the language the text is written in.
    pub async fn render(
        &self,
        text: &str,
        locale: Option<Locale>,
    ) -> Result<Rendered, DomainError> {
        let locale = locale.unwrap_or_else(|| Locale::detect(&strip(text)));
        let mut markup = Markup::default();
        let mut recording = Vec::new();
        let mut steps = Vec::new();
        for clause in clauses(text) {
            for cue in markup.read(&clause) {
                let clip = self.play(&cue, locale).await?;
                steps.push(Step {
                    length: clip.duration(),
                    peak: clip.peak(),
                    cue,
                });
                recording.extend(resample(&to_f32(&clip.pcm), clip.rate, RECORDING_RATE)?);
            }
        }
        Ok(Rendered {
            clip: Clip::from_f32(&recording, RECORDING_RATE),
            steps,
        })
    }

    async fn play(&self, cue: &Cue, locale: Locale) -> Result<Clip, DomainError> {
        Ok(match cue {
            Cue::Say { text, prosody } => {
                let style = VoiceStyle::default().expressed(prosody, self.default_speed);
                let spoken = self.trial.speak_as(text, locale, &style).await?;
                shape(&spoken.pcm, spoken.sample_rate, prosody)
            }
            Cue::Sound(name) => self.sounds.clip(name).await.unwrap_or_else(|| {
                tracing::info!(sound = %name, "no such sound; skipping");
                Clip::silence(Duration::ZERO)
            }),
            Cue::Pause(length) => Clip::silence(*length),
        })
    }
}
