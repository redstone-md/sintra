//! The sources a recording keeps apart: each person, Sintra, music, effects.

use serde::{Deserialize, Serialize};

/// What a layer holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LayerKind {
    /// One person's microphone.
    Speaker,
    /// Sintra's synthesized speech.
    Sintra,
    /// Music and recordings played back into the room.
    Music,
    /// Soundpad sounds and tones.
    Effects,
}

impl LayerKind {
    /// Opus bitrate of the layer, in bits per second: speech needs far less
    /// than music to sound clean.
    pub fn bitrate(self) -> i32 {
        match self {
            Self::Speaker | Self::Sintra => 32_000,
            Self::Music | Self::Effects => 64_000,
        }
    }

    /// How late audio may arrive and still continue the layer without a
    /// gap, in milliseconds. Voice ticks come every 20 ms on songbird's
    /// clock, so a little jitter is absorbed and a pause stays a pause.
    /// Music is read by songbird in bursts ahead of playback; a short delay
    /// between bursts is not silence in the track.
    pub fn slack_ms(self) -> u64 {
        match self {
            Self::Music => 500,
            Self::Speaker | Self::Sintra | Self::Effects => 30,
        }
    }
}

/// A layer of a recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LayerKey {
    /// A Discord user's voice.
    Speaker(u64),
    /// Sintra's speech.
    Sintra,
    /// Music.
    Music,
    /// Sound effects.
    Effects,
}

impl LayerKey {
    /// The kind of audio it holds.
    pub fn kind(self) -> LayerKind {
        match self {
            Self::Speaker(_) => LayerKind::Speaker,
            Self::Sintra => LayerKind::Sintra,
            Self::Music => LayerKind::Music,
            Self::Effects => LayerKind::Effects,
        }
    }

    /// Stable id, used in file names and URLs: `speaker-<user id>`,
    /// `sintra`, `music`, `effects`.
    pub fn id(self) -> String {
        match self {
            Self::Speaker(user) => format!("speaker-{user}"),
            Self::Sintra => "sintra".into(),
            Self::Music => "music".into(),
            Self::Effects => "effects".into(),
        }
    }

    /// The key an id names.
    pub fn parse(id: &str) -> Option<Self> {
        match id {
            "sintra" => Some(Self::Sintra),
            "music" => Some(Self::Music),
            "effects" => Some(Self::Effects),
            other => other
                .strip_prefix("speaker-")
                .and_then(|user| user.parse().ok())
                .map(Self::Speaker),
        }
    }

    /// Label used until a participant is described.
    pub fn default_label(self) -> String {
        match self {
            Self::Speaker(user) => user.to_string(),
            Self::Sintra => "Sintra".into(),
            Self::Music => "Music".into(),
            Self::Effects => "Effects".into(),
        }
    }
}

/// Who a speaker layer belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participant {
    /// Discord user id.
    pub user: u64,
    /// Display name in the guild when they were first heard.
    pub name: String,
    /// `acl.toml` person id, when the account is listed.
    pub person: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::LayerKey;

    #[test]
    fn layer_ids_round_trip_and_reject_paths() {
        for key in [
            LayerKey::Speaker(42),
            LayerKey::Sintra,
            LayerKey::Music,
            LayerKey::Effects,
        ] {
            assert_eq!(LayerKey::parse(&key.id()), Some(key));
        }
        assert_eq!(LayerKey::parse("speaker-../x"), None);
        assert_eq!(LayerKey::parse("mix"), None);
    }
}
