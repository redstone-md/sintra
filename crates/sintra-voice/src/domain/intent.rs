//! Commands the fast path understands.

use crate::domain::recording::RecordAction;
use crate::domain::voice_choice::VoiceChange;
use serde::{Deserialize, Serialize};
use sintra_media::MusicQuery;

/// A volume command: "louder" is +10, "a bit louder" +5, "much louder" +25,
/// "louder by 20" +20, and a number is always percent: "volume 40" sets 40 and
/// "volume 3" sets 3. A 0-10 scale was tried and misread "громкость 3" as 30.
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

    /// Builds an absolute level from a number said with "percent" or "%".
    pub fn from_percent(value: u32) -> Self {
        Self::Set(value.min(u32::from(Self::MAX_LEVEL)) as u8)
    }

    /// Builds a relative change of `points` in the given direction (+1 or -1).
    pub fn by(direction: i16, points: u32) -> Self {
        Self::Step(direction * points.min(u32::from(Self::MAX_LEVEL)) as i16)
    }

    /// The new level after the change, clamped to `0..=ceiling`. `Mute` and `Unmute`
    /// keep the level; the mixer handles them. Going down never reaches 0 (only
    /// mute does) and at low levels moves by at most half the level, so "тише"
    /// at 5 % gives 3 %, not silence.
    pub fn apply(self, current: u8, ceiling: u8) -> u8 {
        let now = i16::from(current);
        let next = match self {
            Self::Step(delta) if delta < 0 && now > 0 => {
                let fall = (-delta).min((now / 2).max(1));
                (now - fall).max(1)
            }
            Self::Step(delta) => now + delta,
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
    /// Play a soundpad sound: «звук бадум-тсс».
    Sound(String),
    /// Start, stop or play a recording: «начни запись».
    Record(RecordAction),
}

#[cfg(test)]
mod tests {
    use super::VolumeChange;

    #[test]
    fn volume_follows_assistant_conventions() {
        assert_eq!(VolumeChange::from_percent(3), VolumeChange::Set(3));
        assert_eq!(VolumeChange::Set(130).apply(50, 150), 130);
        assert_eq!(VolumeChange::Step(VolumeChange::STEP).apply(95, 100), 100);
        assert_eq!(
            VolumeChange::Step(-VolumeChange::BIG_STEP).apply(10, 100),
            5
        );
        // "тише" at 5 % used to give 0 %.
        assert_eq!(VolumeChange::Step(-VolumeChange::STEP).apply(5, 100), 3);
        assert_eq!(VolumeChange::Step(-VolumeChange::STEP).apply(1, 100), 1);
        assert_eq!(VolumeChange::Step(-VolumeChange::STEP).apply(50, 100), 40);
        assert_eq!(VolumeChange::Set(90).apply(50, 70), 70);
    }
}
