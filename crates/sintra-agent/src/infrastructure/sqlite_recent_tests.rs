//! The shared-context log against a temporary file.

use crate::SqliteHistory;
use sintra_memory::{Here, RecentLog, RecentMessage, Speaker};
use sintra_shared::PrincipalId;

fn message(place: &str, text: &str, at: i64) -> RecentMessage {
    RecentMessage {
        place: place.into(),
        voice: false,
        private: true,
        speaker: Speaker::Person,
        text: text.into(),
        at,
    }
}

#[tokio::test]
async fn the_log_leaves_out_the_current_place_and_expired_messages() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(SqliteHistory::FILE_NAME);
    let log = SqliteHistory::open(&path, 8, 40).unwrap().recent();
    let alex = PrincipalId::new("alex");
    let first = [message("telegram:1", "expired", 10)];
    log.append(&alex, &first, 0).await.unwrap();
    let rest = [
        message("dashboard:a", "dashboard", 200),
        message("dashboard_x:1", "lookalike", 300),
        message("telegram:1", "telegram", 400),
    ];
    log.append(&alex, &rest, 100).await.unwrap();
    let texts =
        |found: Vec<RecentMessage>| -> Vec<String> { found.into_iter().map(|m| m.text).collect() };
    let dashboard = Here::Namespace("dashboard".into());
    let found = log.recent(&alex, &dashboard, 0, 10).await.unwrap();
    assert_eq!(texts(found), ["telegram", "lookalike"]);
    let telegram = Here::Conversation("telegram:1".into());
    let found = log.recent(&alex, &telegram, 250, 10).await.unwrap();
    assert_eq!(texts(found), ["lookalike"]);
    log.forget_place("dashboard_x:1").await.unwrap();
    let found = log.recent(&alex, &telegram, 0, 1).await.unwrap();
    assert_eq!(texts(found), ["dashboard"]);
}
