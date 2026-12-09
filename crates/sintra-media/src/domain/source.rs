//! The port every music backend implements.

use crate::domain::query::{MusicQuery, SourceKind};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use sintra_shared::DomainError;

/// A playable item returned by a source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    /// Human-readable title to announce.
    pub title: String,
    /// Source that resolved it.
    pub source: SourceKind,
    /// Source-specific locator: a stream URL, a Spotify URI or a file path.
    pub locator: String,
    /// True for endless streams such as radio.
    pub live: bool,
}

/// A music backend: radio-browser, yt-dlp, librespot or the local library.
#[async_trait]
pub trait MusicSource: Send + Sync {
    /// Which kind of source this is.
    fn kind(&self) -> SourceKind;

    /// Whether the source can serve the query at all, for example radio serves genres
    /// but not a specific track.
    fn accepts(&self, query: &MusicQuery) -> bool;

    /// Finds up to `limit` tracks for the query, best first.
    async fn search(&self, query: &MusicQuery, limit: usize) -> Result<Vec<Track>, DomainError>;
}
