//! What a voice room was doing, saved so a restart can bring it back.

use serde::{Deserialize, Serialize};
use sintra_media::{MusicQuery, Track};

/// A queue entry as saved: a resolved track plays again from its locator; a
/// request still being resolved is searched again from its query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum SavedTrack {
    /// A track a source already found.
    Resolved(Track),
    /// A request whose search had not finished.
    Pending(MusicQuery),
}

/// The state of one guild's voice room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceSnapshot {
    /// The voice channel the bot sat in.
    pub channel: u64,
    /// Music volume in percent.
    pub volume: u8,
    /// The level to return to on unmute, while muted.
    #[serde(default)]
    pub muted_from: Option<u8>,
    /// Whether the music was paused.
    #[serde(default)]
    pub paused: bool,
    /// The queue; the first entry is the one playing.
    #[serde(default)]
    pub queue: Vec<SavedTrack>,
    /// How far into the first entry playback was, in milliseconds.
    #[serde(default)]
    pub position_ms: u64,
}

/// Whether to go back into a saved voice channel after a restart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejoin {
    /// People are there and the bot may connect.
    Yes,
    /// Nobody but bots is there: the bot would leave again when alone.
    NobodyThere,
    /// The channel is gone or the bot lost the right to connect.
    NotAllowed,
}

impl Rejoin {
    /// The decision for a channel with `humans` people in it.
    pub fn decide(humans: usize, allowed: bool) -> Self {
        if !allowed {
            Self::NotAllowed
        } else if humans == 0 {
            Self::NobodyThere
        } else {
            Self::Yes
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Rejoin, SavedTrack, VoiceSnapshot};
    use sintra_media::{MusicQuery, SourceKind, Track};

    #[test]
    fn an_empty_or_forbidden_channel_is_not_rejoined() {
        assert_eq!(Rejoin::decide(0, true), Rejoin::NobodyThere);
        assert_eq!(Rejoin::decide(3, false), Rejoin::NotAllowed);
        assert_eq!(Rejoin::decide(1, true), Rejoin::Yes);
    }

    #[test]
    fn a_snapshot_round_trips_through_json() {
        let snapshot = VoiceSnapshot {
            channel: 9,
            volume: 40,
            muted_from: None,
            paused: true,
            queue: vec![
                SavedTrack::Resolved(Track {
                    title: "Song".into(),
                    source: SourceKind::SoundCloud,
                    locator: "https://soundcloud.com/a/b".into(),
                    live: false,
                }),
                SavedTrack::Pending(MusicQuery::new("jazz")),
            ],
            position_ms: 61_000,
        };
        let json = serde_json::to_string(&snapshot).unwrap();
        assert_eq!(
            serde_json::from_str::<VoiceSnapshot>(&json).unwrap(),
            snapshot
        );
    }
}
