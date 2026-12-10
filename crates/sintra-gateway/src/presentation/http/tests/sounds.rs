//! `/sounds`: the soundpad as the dashboard manages it.

use super::Fixture;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::json;
use tower::ServiceExt;

/// A file dropped into the folder is listed, renamed with a Russian
/// alias, served for preview with its type, and deleted with its file.
#[tokio::test]
async fn sounds_are_listed_renamed_previewed_and_deleted() {
    let fixture = Fixture::new();
    let dir = fixture.dir.path().join("sounds");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bruh.mp3"), b"ID3fake").unwrap();
    let (status, list) = fixture.call(Method::GET, "/api/v1/sounds", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["sounds"][0]["name"], "bruh");
    assert_eq!(list["freesound"], false);

    let change = json!({ "name": "Bruh", "aliases": ["брух"] });
    let (status, renamed) = fixture
        .call(Method::PUT, "/api/v1/sounds/bruh", Some(change))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(renamed["aliases"][0], "брух");

    let request = Request::builder()
        .uri("/api/v1/sounds/bruh/audio")
        .header(header::AUTHORIZATION, format!("Bearer {}", super::TOKEN))
        .body(Body::empty())
        .unwrap();
    let response = fixture.router().oneshot(request).await.unwrap();
    assert_eq!(response.headers()[header::CONTENT_TYPE], "audio/mpeg");
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(&bytes[..], b"ID3fake");

    let (status, _) = fixture
        .call(Method::DELETE, "/api/v1/sounds/bruh", None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!dir.join("bruh.mp3").exists());
    let (status, _) = fixture
        .call(Method::DELETE, "/api/v1/sounds/bruh", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
