//! The sounds of expressive speech: the soundpad's recorded sounds first,
//! then the few tones synthesized on the spot.

mod recipes;
mod synth;

use super::clip::Clip;
use crate::domain::expressive::Tone;
use sintra_soundpad::{RATE, Soundpad};
use std::sync::Arc;

pub use recipes::{LEVEL, LOUDNESS};

/// Where the sounds of `[звук:...]` come from.
#[derive(Default)]
pub struct SoundBank {
    pad: Option<Arc<Soundpad>>,
}

impl SoundBank {
    /// Synthesized tones only.
    pub fn tones() -> Self {
        Self::default()
    }

    /// The sounds of `pad`, then the tones.
    pub fn with_soundpad(pad: Arc<Soundpad>) -> Self {
        Self { pad: Some(pad) }
    }

    /// The soundpad, if any.
    pub fn soundpad(&self) -> Option<&Arc<Soundpad>> {
        self.pad.as_ref()
    }

    /// The audio of the sound `name` names: a soundpad sound when one
    /// matches, else a tone; `None` when nothing does.
    pub async fn clip(&self, name: &str) -> Option<Clip> {
        if let Some(pad) = &self.pad
            && let Some((_, pcm)) = pad.play(name).await
        {
            return Some(Clip::from_f32(&pcm.samples, RATE));
        }
        let tone = Tone::named(name)?;
        Some(Clip::from_f32(&recipes::make(tone), Clip::RATE))
    }

    /// The names to teach the agent: the soundpad's, then the tones' as
    /// `en/ru`.
    pub fn names(&self) -> Vec<String> {
        let pad = self.pad.iter().flat_map(|pad| pad.names());
        let tones = Tone::ALL
            .iter()
            .map(|tone| format!("{}/{}", tone.en()[0], tone.ru()[0]));
        pad.chain(tones).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{LEVEL, LOUDNESS, SoundBank};
    use crate::domain::expressive::Tone;
    use std::time::Duration;

    /// Every tone is short, audible and quieter than speech, and plays by
    /// its Russian name.
    #[tokio::test]
    async fn tones_are_short_and_quiet() {
        let bank = SoundBank::tones();
        for tone in Tone::ALL {
            let clip = bank.clip(tone.ru()[0]).await.expect("a tone");
            let length = clip.duration();
            assert!(length > Duration::from_millis(80), "{tone:?} {length:?}");
            assert!(length < Duration::from_secs(2), "{tone:?} {length:?}");
            let peak = clip.peak();
            assert!(peak > 0.05 && peak <= LEVEL + 0.001, "{tone:?} {peak}");
            let power = clip
                .pcm
                .iter()
                .map(|s| (f32::from(*s) / 32_768.0).powi(2))
                .sum::<f32>();
            let rms = (power / clip.pcm.len() as f32).sqrt();
            assert!(rms <= LOUDNESS * 1.01, "{tone:?} {rms}");
        }
        assert!(bank.clip("мяу").await.is_none());
    }
}
