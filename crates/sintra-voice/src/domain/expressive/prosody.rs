//! How a stretch of speech is voiced: the mood, volume and pace the agent
//! asked for, and the signal changes they come down to.

use sintra_speech_protocol::{MAX_SPEED, MIN_SPEED};

/// A mood the agent can voice. Piper has no emotion control, so each mood
/// is approximated by pace, pitch and loudness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Mood {
    /// The voice as configured.
    #[default]
    Neutral,
    /// Brighter, a little faster and higher.
    Happy,
    /// Slower, quieter and lower.
    Sad,
    /// Faster, louder and higher.
    Excited,
    /// Unhurried and a little quieter.
    Calm,
    /// Noticeably higher.
    Surprised,
    /// Slow, low and hushed.
    Mysterious,
    /// A little slower and lower.
    Serious,
}

/// Loudness relative to normal speech.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Volume {
    /// As configured.
    #[default]
    Normal,
    /// About half as loud.
    Soft,
    /// Louder, held below full scale by the limiter.
    Loud,
    /// Unvoiced, breathy speech.
    Whisper,
}

/// Speaking pace on top of the chosen speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tempo {
    /// As configured.
    #[default]
    Normal,
    /// About a fifth faster.
    Fast,
    /// About a sixth slower.
    Slow,
}

/// The current mood, volume and pace of a reply. Each tag changes one of
/// them; the rest carry on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Voicing {
    /// Mood of the voice.
    pub mood: Mood,
    /// Loudness.
    pub volume: Volume,
    /// Pace.
    pub tempo: Tempo,
}

impl Voicing {
    /// The signal changes this voicing comes down to.
    pub fn prosody(&self) -> Prosody {
        let mood = self.mood.prosody();
        let volume = self.volume.prosody();
        let tempo = self.tempo.prosody();
        Prosody {
            gain_db: mood.gain_db + volume.gain_db,
            speed: mood.speed * volume.speed * tempo.speed,
            pitch: mood.pitch,
            whisper: volume.whisper,
        }
    }
}

impl Mood {
    fn prosody(self) -> Prosody {
        let (speed, gain_db, pitch) = match self {
            Self::Neutral => (1.0, 0.0, 0.0),
            Self::Happy => (1.06, 1.0, 1.5),
            Self::Sad => (0.88, -3.0, -1.5),
            Self::Excited => (1.12, 2.0, 2.5),
            Self::Calm => (0.92, -2.0, -0.5),
            Self::Surprised => (1.0, 1.0, 3.0),
            Self::Mysterious => (0.88, -5.0, -2.0),
            Self::Serious => (0.95, 0.0, -1.0),
        };
        Prosody {
            speed,
            gain_db,
            pitch,
            whisper: false,
        }
    }
}

impl Volume {
    fn prosody(self) -> Prosody {
        let (gain_db, speed, whisper) = match self {
            Self::Normal => (0.0, 1.0, false),
            Self::Soft => (-7.0, 1.0, false),
            Self::Loud => (4.0, 1.0, false),
            Self::Whisper => (-2.0, 0.92, true),
        };
        Prosody {
            gain_db,
            speed,
            pitch: 0.0,
            whisper,
        }
    }
}

impl Tempo {
    fn prosody(self) -> Prosody {
        let speed = match self {
            Self::Normal => 1.0,
            Self::Fast => 1.18,
            Self::Slow => 0.85,
        };
        Prosody {
            speed,
            ..Prosody::NEUTRAL
        }
    }
}

/// Signal changes for one stretch of speech.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prosody {
    /// Loudness change in decibels; a limiter keeps the result below full scale.
    pub gain_db: f32,
    /// Pace as a factor of the chosen speed.
    pub speed: f32,
    /// Pitch shift in semitones.
    pub pitch: f32,
    /// Replace the voiced sound with breath.
    pub whisper: bool,
}

impl Default for Prosody {
    fn default() -> Self {
        Self::NEUTRAL
    }
}

impl Prosody {
    /// No change.
    pub const NEUTRAL: Self = Self {
        gain_db: 0.0,
        speed: 1.0,
        pitch: 0.0,
        whisper: false,
    };

    /// Whether the speech passes through unchanged.
    pub fn is_neutral(&self) -> bool {
        *self == Self::NEUTRAL
    }

    /// Frequency factor of the pitch shift.
    pub fn pitch_ratio(&self) -> f32 {
        2f32.powf(self.pitch / 12.0)
    }

    /// The speed to ask the engine for, from the voice's `base` speed. The
    /// pitch is raised by playing the audio at a higher rate, which also
    /// speeds it up, so the engine speaks slower by the same factor.
    pub fn engine_speed(&self, base: f32) -> f32 {
        (base * self.speed / self.pitch_ratio()).clamp(MIN_SPEED, MAX_SPEED)
    }

    /// The rate to play audio synthesized at `native` Hz at, which shifts
    /// its pitch.
    pub fn playback_rate(&self, native: u32) -> u32 {
        (native as f32 * self.pitch_ratio()).round() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::{Mood, Prosody, Voicing};

    /// A pitch shift by resampling must not change the pace the listener hears.
    #[test]
    fn pitch_keeps_the_pace() {
        let happy = Voicing {
            mood: Mood::Happy,
            ..Voicing::default()
        }
        .prosody();
        let heard = happy.engine_speed(1.0) * happy.playback_rate(22_050) as f32 / 22_050.0;
        assert!((heard - happy.speed).abs() < 0.01, "{heard}");
        assert!(Voicing::default().prosody().is_neutral());
        assert_eq!(Prosody::NEUTRAL.playback_rate(22_050), 22_050);
    }
}
