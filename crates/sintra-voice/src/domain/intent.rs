//! Commands the fast path understands.

use crate::domain::voice_choice::VoiceChange;
use serde::{Deserialize, Serialize};
use sintra_media::MusicQuery;

/// A volume command, with Google Assistant and Siri semantics: "louder" is +10,
/// "a bit louder" +5, "much louder" +25, "louder by 20" +20, "volume 40" sets 40,
/// "volume 7" on a 0-10 scale sets 70 and "volume 7%" sets 7.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VolumeChange {
    /// Relative change in percentage points.
    Step(i16),
    /// Absolute level in percent.
    Set(u8),
    /// Silence output and remember the level.
    Mute,
    /// Restore the level before mute.
    Unmute,
}

impl VolumeChange {
    /// Default step for "louder" and "quieter".
    pub const STEP: i16 = 10;
    /// Step for "a bit louder".
    pub const SMALL_STEP: i16 = 5;
    /// Step for "much louder".
    pub const BIG_STEP: i16 = 25;

    /// Highest level a command can carry. The configured ceiling, at most this, is
    /// applied later by [`VolumeChange::apply`].
    pub const MAX_LEVEL: u8 = 150;

    /// Builds an absolute level from a spoken number without a percent sign: values
    /// up to 10 are read on a 0-10 scale.
    pub fn from_spoken_level(value: u32) -> Self {
        if value <= 10 {
            Self::Set(value as u8 * 10)
        } else {
            Self::from_percent(value)
        }
    }

    /// Builds an absolute level from a number said with "percent" or "%".
    pub fn from_percent(value: u32) -> Self {
        Self::Set(value.min(u32::from(Self::MAX_LEVEL)) as u8)
    }

    /// Builds a relative change of `points` in the given direction (+1 or -1).
    pub fn by(direction: i16, points: u32) -> Self {
        Self::Step(direction * points.min(u32::from(Self::MAX_LEVEL)) as i16)
    }

    /// The new level after the change, clamped to `0..=ceiling`. `Mute` and `Unmute`
    /// keep the level; the mixer handles them.
    pub fn apply(self, current: u8, ceiling: u8) -> u8 {
        let next = match self {
            Self::Step(delta) => i16::from(current) + delta,
            Self::Set(level) => i16::from(level),
            Self::Mute | Self::Unmute => i16::from(current),
        };
        next.clamp(0, i16::from(ceiling)) as u8
    }
}

/// A command answered without the LLM.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FastIntent {
    /// Start playing something.
    Play(MusicQuery),
    /// Pause playback.
    Pause,
    /// Resume paused playback.
    Resume,
    /// Stop playback and clear the queue.
    Stop,
    /// Skip to the next track or station.
    Skip,
    /// Say what is playing.
    NowPlaying,
    /// Change the volume.
    Volume(VolumeChange),
    /// Change Sintra's own voice or speaking rate.
    Voice(VoiceChange),
}

#[cfg(test)]
mod tests {
    use super::VolumeChange;

    #[test]
    fn volume_follows_assistant_conventions() {
        assert_eq!(VolumeChange::from_spoken_level(7), VolumeChange::Set(70));
        assert_eq!(VolumeChange::from_spoken_level(40), VolumeChange::Set(40));
        assert_eq!(VolumeChange::from_spoken_level(130), VolumeChange::Set(130));
        assert_eq!(VolumeChange::from_percent(7), VolumeChange::Set(7));
        assert_eq!(VolumeChange::Set(130).apply(50, 150), 130);
        assert_eq!(VolumeChange::Step(VolumeChange::STEP).apply(95, 100), 100);
        assert_eq!(
            VolumeChange::Step(-VolumeChange::BIG_STEP).apply(10, 100),
            0
        );
        assert_eq!(VolumeChange::Set(90).apply(50, 70), 70);
    }
}
