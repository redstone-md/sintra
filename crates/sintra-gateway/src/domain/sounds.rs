//! What `/api/v1/sounds` sends and accepts.

use serde::{Deserialize, Serialize};
use sintra_soundpad::{Candidate, SoundEntry};

/// `GET /sounds`.
#[derive(Debug, Serialize)]
pub struct SoundsDto {
    /// The soundpad directory.
    pub dir: String,
    /// Longest a sound plays, in seconds.
    pub max_seconds: u64,
    /// Whether Freesound can be searched: `FREESOUND_API_KEY` is set.
    pub freesound: bool,
    /// Every sound.
    pub sounds: Vec<SoundEntry>,
}

/// `GET /sounds/search?q=`.
#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    /// What to look for.
    pub q: String,
}

/// The answer to a search.
#[derive(Debug, Serialize)]
pub struct SearchDto {
    /// Local sounds that match.
    pub soundpad: Vec<SoundEntry>,
    /// Internet results, not stored yet.
    pub internet: Vec<Candidate>,
}

/// `POST /sounds/fetch`: one of `candidate`, `url` or `query`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FetchBody {
    /// A result of an earlier search.
    #[serde(default)]
    pub candidate: Option<Candidate>,
    /// A sound page, audio file or video link.
    #[serde(default)]
    pub url: Option<String>,
    /// The best match of this search.
    #[serde(default)]
    pub query: Option<String>,
    /// Name to store it under.
    #[serde(default)]
    pub name: Option<String>,
    /// Other names.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// Where a clip of a video starts, in seconds.
    #[serde(default)]
    pub start_seconds: u64,
}

/// `POST /sounds/upload?name=&ext=`: the body is the file.
#[derive(Debug, Deserialize)]
pub struct UploadQuery {
    /// The sound's name.
    pub name: String,
    /// The file's extension: mp3, ogg, opus, wav, flac or m4a.
    pub ext: String,
}
