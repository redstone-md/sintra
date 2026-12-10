//! Chooses which sources to try for a request, in order, and what to ask each.

use crate::domain::query::{MusicQuery, SourceKind};
use crate::domain::request::RequestKind;
use crate::domain::source::MusicSource;
use std::sync::Arc;

/// Orders the registered sources for a request.
///
/// - A source the user named ("на радио", "from soundcloud") is the only candidate.
/// - A URL goes to the URL source.
/// - A genre or mood ("включи джаз") prefers endless streams: radio first,
///   then a catalogue search for a mix of it.
/// - A genre with a modifier ("реп классика") is a catalogue search for a mix.
/// - Anything else is a specific artist or track: catalogue sources in the
///   order `[music] sources` lists them.
pub struct SourceRouter {
    sources: Vec<Arc<dyn MusicSource>>,
}

/// Sources that search a catalogue of tracks rather than stations or links.
const CATALOGUES: [SourceKind; 4] = [
    SourceKind::SoundCloud,
    SourceKind::YouTube,
    SourceKind::Spotify,
    SourceKind::Local,
];

impl SourceRouter {
    /// Creates a router over the enabled sources, in configured order.
    pub fn new(sources: Vec<Arc<dyn MusicSource>>) -> Self {
        Self { sources }
    }

    /// Each source to try for a request of `kind`, best first, with the
    /// query it is asked. Empty when nothing can serve it.
    pub fn plan(
        &self,
        query: &MusicQuery,
        kind: &RequestKind,
    ) -> Vec<(Arc<dyn MusicSource>, MusicQuery)> {
        let with_text = |text: &str| MusicQuery {
            text: text.to_owned(),
            source: query.source,
        };
        self.sources_for(query, kind)
            .into_iter()
            .map(|source| {
                let radio = source.kind() == SourceKind::Radio;
                let asked = match kind {
                    RequestKind::Station { tag } if radio => with_text(tag),
                    RequestKind::Station { tag } => with_text(&format!("{tag} mix")),
                    RequestKind::Mix { genre, .. } if radio => with_text(genre),
                    RequestKind::Mix { search, .. } => with_text(search),
                    RequestKind::Generic => with_text(""),
                    RequestKind::Link | RequestKind::Specific => query.clone(),
                };
                (source, asked)
            })
            .filter(|(source, asked)| source.accepts(asked))
            .collect()
    }

    fn sources_for(&self, query: &MusicQuery, kind: &RequestKind) -> Vec<Arc<dyn MusicSource>> {
        let by_kind = |kind: SourceKind| self.sources.iter().filter(move |s| s.kind() == kind);
        let catalogues = || {
            self.sources
                .iter()
                .filter(|s| CATALOGUES.contains(&s.kind()))
        };
        match (query.source, kind) {
            (Some(named), _) => by_kind(named).cloned().collect(),
            (None, RequestKind::Link) => by_kind(SourceKind::Url).cloned().collect(),
            (None, RequestKind::Station { .. } | RequestKind::Generic) => {
                by_kind(SourceKind::Radio)
                    .chain(catalogues())
                    .cloned()
                    .collect()
            }
            (None, RequestKind::Mix { .. } | RequestKind::Specific) => {
                catalogues().cloned().collect()
            }
        }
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
        fn accepts(&self, q: &MusicQuery) -> bool {
            self.0 == SourceKind::Radio || !q.text.is_empty()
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
        let kind = crate::domain::genre::GenreDictionary.classify(&q.text);
        r.plan(&q, &kind).iter().map(|(s, _)| s.kind()).collect()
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
        assert_eq!(
            kinds(&r, MusicQuery::new("реп классика")),
            [SourceKind::SoundCloud]
        );
    }

    #[test]
    fn each_source_is_asked_in_its_own_terms() {
        let r = router(&[SourceKind::Radio, SourceKind::YouTube]);
        let q = MusicQuery::new("джаз");
        let kind = crate::domain::genre::GenreDictionary.classify(&q.text);
        let asked: Vec<String> = r.plan(&q, &kind).into_iter().map(|(_, q)| q.text).collect();
        assert_eq!(asked, ["jazz", "jazz mix"]);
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
