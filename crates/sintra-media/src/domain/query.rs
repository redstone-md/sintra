//! A request to play something.

use serde::{Deserialize, Serialize};

/// Where audio can come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    /// Internet radio found through radio-browser.info.
    Radio,
    /// The owner's Spotify Premium through librespot. Opt-in, off by default.
    Spotify,
    /// SoundCloud through yt-dlp.
    SoundCloud,
    /// YouTube through yt-dlp.
    YouTube,
    /// Files in the configured music folder.
    Local,
    /// A direct stream or page URL.
    Url,
}

/// What the user asked to hear, after the source words were stripped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MusicQuery {
    /// What to look for: a genre, artist, track, station or URL.
    pub text: String,
    /// Set when the user named a source, as in "на радио" or "from soundcloud".
    pub source: Option<SourceKind>,
}

impl MusicQuery {
    /// Creates a query with no explicit source.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            source: None,
        }
    }

    /// Whether the text looks like a URL.
    pub fn is_url(&self) -> bool {
        self.text.starts_with("http://") || self.text.starts_with("https://")
    }
}
