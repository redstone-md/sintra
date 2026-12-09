//! Chooses which sources to try for a request, in order.

use crate::domain::genre::GenreDictionary;
use crate::domain::query::{MusicQuery, SourceKind};
use crate::domain::source::MusicSource;
use std::sync::Arc;

/// Orders the registered sources for a query.
///
/// - A source the user named ("на радио", "from soundcloud") is the only candidate.
/// - A URL goes to the URL source.
/// - A genre or mood ("включи джаз") prefers endless streams: radio first.
/// - Anything else is a specific artist or track: catalogue sources first.
pub struct SourceRouter {
    sources: Vec<Arc<dyn MusicSource>>,
    genre_order: Vec<SourceKind>,
    track_order: Vec<SourceKind>,
    genres: GenreDictionary,
}

impl SourceRouter {
    /// Default order for genre and mood requests.
    pub const GENRE_ORDER: [SourceKind; 4] = [
        SourceKind::Radio,
        SourceKind::Spotify,
        SourceKind::SoundCloud,
        SourceKind::YouTube,
    ];

    /// Default order for a specific artist, album or track.
    pub const TRACK_ORDER: [SourceKind; 4] = [
        SourceKind::Spotify,
        SourceKind::SoundCloud,
        SourceKind::YouTube,
        SourceKind::Local,
    ];

    /// Creates a router over the enabled sources with the default orders.
    pub fn new(sources: Vec<Arc<dyn MusicSource>>) -> Self {
        Self {
            sources,
            genre_order: Self::GENRE_ORDER.to_vec(),
            track_order: Self::TRACK_ORDER.to_vec(),
            genres: GenreDictionary,
        }
    }

    /// Sources to try for the query, best first. Empty when nothing can serve it.
    pub fn route(&self, query: &MusicQuery) -> Vec<Arc<dyn MusicSource>> {
        let order: &[SourceKind] = match query.source {
            Some(kind) => &[kind],
            None if query.is_url() => &[SourceKind::Url],
            None if self.genres.is_genre(&query.text) => &self.genre_order,
            None => &self.track_order,
        };
        order
            .iter()
            .filter_map(|kind| self.sources.iter().find(|s| s.kind() == *kind))
            .filter(|s| s.accepts(query))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::source::Track;
    use async_trait::async_trait;
    use sintra_shared::DomainError;

    struct Fake(SourceKind);

    #[async_trait]
    impl MusicSource for Fake {
        fn kind(&self) -> SourceKind {
            self.0
        }
        fn accepts(&self, _: &MusicQuery) -> bool {
            true
        }
        async fn search(&self, _: &MusicQuery, _: usize) -> Result<Vec<Track>, DomainError> {
            Ok(Vec::new())
        }
    }

    fn router(kinds: &[SourceKind]) -> SourceRouter {
        SourceRouter::new(
            kinds
                .iter()
                .map(|k| Arc::new(Fake(*k)) as Arc<dyn MusicSource>)
                .collect(),
        )
    }

    fn kinds(r: &SourceRouter, q: MusicQuery) -> Vec<SourceKind> {
        r.route(&q).iter().map(|s| s.kind()).collect()
    }

    #[test]
    fn genre_goes_to_radio_and_artist_to_catalogue() {
        let r = router(&[SourceKind::SoundCloud, SourceKind::Radio]);
        assert_eq!(
            kinds(&r, MusicQuery::new("джаз")),
            [SourceKind::Radio, SourceKind::SoundCloud]
        );
        assert_eq!(
            kinds(&r, MusicQuery::new("кино группа крови")),
            [SourceKind::SoundCloud]
        );
    }

    #[test]
    fn a_named_source_is_the_only_candidate() {
        let r = router(&[SourceKind::SoundCloud, SourceKind::Radio]);
        let q = MusicQuery {
            text: "джаз".into(),
            source: Some(SourceKind::SoundCloud),
        };
        assert_eq!(kinds(&r, q), [SourceKind::SoundCloud]);
        let q = MusicQuery {
            text: "джаз".into(),
            source: Some(SourceKind::Spotify),
        };
        assert!(kinds(&r, q).is_empty());
    }
}
