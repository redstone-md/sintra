//! Finds one playable track for a request across the routed sources.

use crate::application::router::SourceRouter;
use crate::domain::query::MusicQuery;
use crate::domain::source::Track;
use sintra_shared::{DomainError, ErrorKind};

/// Candidates asked from each source; the first playable one wins.
const CANDIDATES: usize = 3;

/// Tries the sources the router picks, in order, until one finds something.
pub struct MusicCatalog {
    router: SourceRouter,
}

impl MusicCatalog {
    /// A catalog over the router's sources.
    pub fn new(router: SourceRouter) -> Self {
        Self { router }
    }

    /// Up to [`CANDIDATES`] tracks from the first source that has any. When
    /// every source fails, the first failure is reported, because it comes
    /// from the source the user most likely meant.
    pub async fn find(&self, query: &MusicQuery) -> Result<Vec<Track>, DomainError> {
        let sources = self.router.route(query);
        if sources.is_empty() {
            return Err(DomainError::invalid(
                "no enabled music source can play that",
            ));
        }
        let mut first_error = None;
        for source in sources {
            match source.search(query, CANDIDATES).await {
                Ok(tracks) if !tracks.is_empty() => return Ok(tracks),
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
}
