//! `/recordings`: a finished recording listed, served with ranges and
//! deleted; room actions without Discord voice.

use super::Fixture;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::json;
use sintra_recording::{
    LayerKey, LibrarySettings, RecordingLibrary, RecordingLimits, RoomInfo, Session, SessionStart,
    StopReason,
};
use tower::ServiceExt;

/// The library in `dir/recordings`.
pub(super) fn library(dir: &std::path::Path) -> RecordingLibrary {
    RecordingLibrary::new(LibrarySettings {
        dir: dir.join("recordings"),
        limits: RecordingLimits::default(),
    })
}

fn record(dir: &std::path::Path) -> String {
    let start = SessionStart {
        id: uuid::Uuid::now_v7().to_string(),
        room: RoomInfo {
            guild: "1".into(),
            channel: "2".into(),
            name: "General".into(),
        },
        started_by: None,
        started_at: jiff::Timestamp::now(),
    };
    let mut session = Session::create(&dir.join("recordings"), start).unwrap();
    let tone: Vec<f32> = (0..48_000).map(|n| (n as f32 / 20.0).sin() * 0.3).collect();
    session.push(LayerKey::Sintra, 0, tone).unwrap();
    let manifest = session.finish(96_000, StopReason::Requested, 0).unwrap();
    manifest.id
}

#[tokio::test]
async fn recordings_are_listed_served_in_ranges_and_deleted() {
    let fixture = Fixture::new();
    let id = record(fixture.dir.path());
    let (status, list) = fixture.call(Method::GET, "/api/v1/recordings", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["recordings"][0]["id"], id.as_str());
    assert_eq!(list["recordings"][0]["layers"][0]["id"], "sintra");
    assert_eq!(list["rooms"], json!([]));

    let request = Request::builder()
        .uri(format!("/api/v1/recordings/{id}/audio/sintra"))
        .header(header::AUTHORIZATION, format!("Bearer {}", super::TOKEN))
        .header(header::RANGE, "bytes=0-3")
        .body(Body::empty())
        .unwrap();
    let response = fixture.router().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "audio/ogg; codecs=opus"
    );
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(&bytes[..], b"OggS");

    let (status, _) = fixture
        .call(
            Method::GET,
            &format!("/api/v1/recordings/{id}/audio/..%2Fx"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = fixture
        .call(Method::POST, "/api/v1/recordings/rooms/1:2/start", None)
        .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "no Discord voice here");

    let path = format!("/api/v1/recordings/{id}");
    let (status, _) = fixture.call(Method::DELETE, &path, None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = fixture.call(Method::GET, &path, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
