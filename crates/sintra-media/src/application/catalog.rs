//! Finds playable tracks for a request across the routed sources.

use crate::application::router::SourceRouter;
use crate::domain::genre::GenreDictionary;
use crate::domain::matching::rank;
use crate::domain::query::MusicQuery;
use crate::domain::request::RequestKind;
use crate::domain::source::Track;
use crate::domain::spotify::{SpotifyKind, SpotifyLink, SpotifyReader};
use sintra_shared::{DomainError, ErrorKind};
use std::sync::Arc;

/// Candidates asked from each source; the first playable one wins.
const CANDIDATES: usize = 3;
/// Candidates for a specific track, ranked by how well their titles match.
const TRACK_CANDIDATES: usize = 5;

/// Tries the sources the router picks, in order, until one finds something.
pub struct MusicCatalog {
    router: SourceRouter,
    spotify: Option<Arc<dyn SpotifyReader>>,
}

impl MusicCatalog {
    /// A catalog over the router's sources.
    pub fn new(router: SourceRouter) -> Self {
        Self {
            router,
            spotify: None,
        }
    }

    /// Plays Spotify links by searching the other catalogues for the artist
    /// and title `reader` finds.
    pub fn with_spotify(mut self, reader: Arc<dyn SpotifyReader>) -> Self {
        self.spotify = Some(reader);
        self
    }

    /// What kind of request `query` is.
    pub fn classify(&self, query: &MusicQuery) -> RequestKind {
        GenreDictionary.classify(&query.text)
    }

    /// Candidates from the first source that has any, best first. When every
    /// source fails, the first failure is reported, because it comes from
    /// the source the user most likely meant.
    pub async fn find(&self, query: &MusicQuery) -> Result<Vec<Track>, DomainError> {
        let query = self.read_link(query).await?;
        let kind = self.classify(&query);
        let plan = self.router.plan(&query, &kind);
        if plan.is_empty() {
            return Err(DomainError::invalid(
                "no enabled music source can play that",
            ));
        }
        let limit = match kind {
            RequestKind::Specific => TRACK_CANDIDATES,
            _ => CANDIDATES,
        };
        let mut first_error = None;
        for (source, asked) in plan {
            let started = std::time::Instant::now();
            let found = source.search(&asked, limit).await;
            let labels = [
                ("source", format!("{:?}", source.kind()).to_lowercase()),
                (
                    "outcome",
                    if found.is_ok() { "ok" } else { "error" }.to_owned(),
                ),
            ];
            metrics::histogram!("music.search_ms", &labels)
                .record(started.elapsed().as_secs_f64() * 1000.0);
            match found {
                Ok(tracks) if !tracks.is_empty() => {
                    return Ok(match kind {
                        RequestKind::Specific => rank(&asked.text, tracks),
                        _ => tracks,
                    });
                }
                Ok(_) => {}
                Err(error) => {
                    tracing::info!(source = ?source.kind(), error = %error.message(), "music source failed");
                    first_error.get_or_insert(error);
                }
            }
        }
        Err(first_error
            .unwrap_or_else(|| DomainError::new(ErrorKind::NotFound, "nothing found to play")))
    }

    /// A Spotify link as a search for its artist and title; other queries
    /// unchanged.
    async fn read_link(&self, query: &MusicQuery) -> Result<MusicQuery, DomainError> {
        let Some(link) = SpotifyLink::parse(&query.text) else {
            return Ok(query.clone());
        };
        if link.kind == SpotifyKind::Other {
            return Err(DomainError::invalid(
                "Spotify playlists, podcasts and shows cannot be played; send a track, album or artist link",
            ));
        }
        let reader = self
            .spotify
            .as_ref()
            .ok_or_else(|| DomainError::invalid("Spotify links are not supported in this setup"))?;
        let text = reader.search_text(&link).await?;
        tracing::info!(kind = ?link.kind, "a Spotify link became a catalogue search");
        Ok(MusicQuery::new(text))
    }
}
