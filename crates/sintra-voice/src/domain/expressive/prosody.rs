//! How a stretch of speech is voiced: the mood, volume and pace the agent
//! asked for, and the signal changes they come down to.

use sintra_speech_protocol::{MAX_SPEED, MIN_SPEED};

/// A mood the agent can voice. Piper has no emotion control, and shifting
/// its pitch afterwards also shifts the formants, which makes a voice sound
/// like a chipmunk or a robot. So a mood is only a gentle change of pace
/// and loudness; the words and punctuation the agent picks carry the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Mood {
    /// The voice as configured.
    #[default]
    Neutral,
    /// A little faster and brighter.
    Happy,
    /// Slower and quieter.
    Sad,
    /// Faster and louder.
    Excited,
    /// Unhurried and a little quieter.
    Calm,
    /// A touch faster and louder.
    Surprised,
    /// Slow and hushed.
    Mysterious,
    /// A little slower.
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
    /// Much softer and a little slower. Not a real whisper: replacing the
    /// voice with noise sounded like a broken radio.
    Whisper,
}

/// Speaking pace on top of the chosen speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tempo {
    /// As configured.
    #[default]
    Normal,
    /// About a seventh faster.
    Fast,
    /// About an eighth slower.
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
        let (mood, volume, tempo) = (
            self.mood.prosody(),
            self.volume.prosody(),
            self.tempo.prosody(),
        );
        Prosody {
            gain_db: mood.gain_db + volume.gain_db + tempo.gain_db,
            speed: mood.speed * volume.speed * tempo.speed,
        }
    }
}

impl Mood {
    fn prosody(self) -> Prosody {
        let (speed, gain_db) = match self {
            Self::Neutral => (1.0, 0.0),
            Self::Happy => (1.05, 1.0),
            Self::Sad => (0.92, -2.0),
            Self::Excited => (1.08, 2.0),
            Self::Calm => (0.95, -1.5),
            Self::Surprised => (1.04, 1.5),
            Self::Mysterious => (0.93, -3.0),
            Self::Serious => (0.97, 0.0),
        };
        Prosody { gain_db, speed }
    }
}

impl Volume {
    fn prosody(self) -> Prosody {
        let (gain_db, speed) = match self {
            Self::Normal => (0.0, 1.0),
            Self::Soft => (-6.0, 1.0),
            Self::Loud => (3.0, 1.0),
            Self::Whisper => (-8.0, 0.94),
        };
        Prosody { gain_db, speed }
    }
}

impl Tempo {
    fn prosody(self) -> Prosody {
        let speed = match self {
            Self::Normal => 1.0,
            Self::Fast => 1.15,
            Self::Slow => 0.88,
        };
        Prosody {
            speed,
            ..Prosody::NEUTRAL
        }
    }
}

/// Signal changes for one stretch of speech: loudness after the engine and
/// pace through the engine. Nothing else is done to the voice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prosody {
    /// Loudness change in decibels; a limiter keeps the result below full scale.
    pub gain_db: f32,
    /// Pace as a factor of the chosen speed.
    pub speed: f32,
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
    };

    /// Whether the speech passes through unchanged.
    pub fn is_neutral(&self) -> bool {
        *self == Self::NEUTRAL
    }

    /// The speed to ask the engine for, from the voice's `base` speed.
    pub fn engine_speed(&self, base: f32) -> f32 {
        (base * self.speed).clamp(MIN_SPEED, MAX_SPEED)
    }
}

#[cfg(test)]
mod tests {
    use super::{Mood, Tempo, Voicing, Volume};

    /// Every mood stays within a tenth of normal pace and a few decibels,
    /// so tags color the voice without distorting it.
    #[test]
    fn moods_are_gentle() {
        let moods = [
            Mood::Happy,
            Mood::Sad,
            Mood::Excited,
            Mood::Calm,
            Mood::Surprised,
            Mood::Mysterious,
            Mood::Serious,
        ];
        for mood in moods {
            let prosody = Voicing {
                mood,
                ..Voicing::default()
            }
            .prosody();
            assert!((0.9..=1.1).contains(&prosody.speed), "{mood:?}");
            assert!(prosody.gain_db.abs() <= 3.0, "{mood:?}");
        }
        let whisper = Voicing {
            volume: Volume::Whisper,
            tempo: Tempo::Normal,
            ..Voicing::default()
        }
        .prosody();
        assert!(whisper.gain_db < -6.0 && whisper.speed < 1.0);
        assert!(Voicing::default().prosody().is_neutral());
    }
}
