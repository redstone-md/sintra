use super::{FetchLimits, FetchRequest, SoundFetcher, Target};
use crate::application::ports::SoundSource;
use crate::application::test_support::{Site, pad};
use crate::domain::entry::SourceKind;
use crate::infrastructure::sources::MyInstants;
use std::sync::Arc;

const SEARCH: &str = include_str!("../infrastructure/fixtures/myinstants_search.html");

fn fetcher(dir: &std::path::Path, site: Site) -> SoundFetcher {
    let http = Arc::new(site);
    let source: Arc<dyn SoundSource> = Arc::new(MyInstants::new(http.clone()));
    let limits = FetchLimits {
        max_bytes: 64,
        ..FetchLimits::default()
    };
    SoundFetcher::new(Arc::new(pad(dir)), http, vec![source], limits)
}

/// A query downloads the first MyInstants result and keeps where it came
/// from and its licence note.
#[tokio::test]
async fn a_query_adds_the_first_result_with_its_source() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site(vec![
        (
            "https://www.myinstants.com/en/search/",
            "text/html",
            SEARCH.into(),
        ),
        (
            "https://www.myinstants.com/media/sounds/",
            "audio/mpeg",
            vec![1; 3],
        ),
    ]);
    let mut request = FetchRequest::new(Target::Query("bruh".into()));
    request.aliases = vec!["брух".into()];
    let entry = fetcher(dir.path(), site).fetch(request).await.unwrap();
    assert_eq!(
        (entry.name.as_str(), entry.file.as_str()),
        ("BRUH", "bruh.mp3")
    );
    assert_eq!(entry.source, SourceKind::MyInstants);
    assert!(entry.licence.unwrap().contains("myinstants"));
    assert!(dir.path().join("bruh.mp3").is_file());
}

/// Oversized files, web pages without a clipper and non-audio types are
/// refused and leave nothing behind.
#[tokio::test]
async fn oversized_and_non_audio_links_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let site = Site(vec![
        ("https://big.example/", "audio/mpeg", vec![1; 65]),
        (
            "https://page.example/",
            "text/html",
            b"<html></html>".to_vec(),
        ),
        ("https://img.example/", "image/png", vec![1; 3]),
    ]);
    let fetcher = fetcher(dir.path(), site);
    for link in [
        "https://big.example/a.mp3",
        "https://page.example/watch",
        "https://img.example/a.png",
        "ftp://files.example/a.mp3",
    ] {
        let request = FetchRequest::new(Target::Url(link.into()));
        assert!(fetcher.fetch(request).await.is_err(), "{link}");
    }
    assert!(fetcher.soundpad().list().is_empty());
}
