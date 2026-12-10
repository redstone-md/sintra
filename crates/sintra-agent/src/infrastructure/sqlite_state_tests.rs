//! The runtime state table against a temporary file.

use crate::SqliteHistory;
use rusqlite::{Connection, params};
use sintra_shared::StateStore;
use std::time::Duration;

#[tokio::test]
async fn state_survives_reopening_and_stale_entries_are_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(SqliteHistory::FILE_NAME);
    {
        let state = SqliteHistory::open(&path, 8, 40).unwrap().state();
        state.save("voice", "1", "fresh".into()).await.unwrap();
        state.save("voice", "2", "stale".into()).await.unwrap();
        state.save("voice", "3", "gone".into()).await.unwrap();
        state.remove("voice", "3").await.unwrap();
        state
            .save("model", "1", "other scope".into())
            .await
            .unwrap();
    }
    // Ages the second entry by a day, as if saved before a long outage.
    Connection::open(&path)
        .unwrap()
        .execute(
            "UPDATE runtime_state SET updated_at = updated_at - ?1 WHERE key = '2'",
            params![86_400_000_i64],
        )
        .unwrap();
    let state = SqliteHistory::open(&path, 8, 40).unwrap().state();
    let all = state.load("voice", None).await.unwrap();
    assert_eq!(all.len(), 2, "no age limit keeps both");
    let recent = state
        .load("voice", Some(Duration::from_secs(6 * 3600)))
        .await
        .unwrap();
    assert_eq!(recent.len(), 1);
    assert_eq!(
        (recent[0].key.as_str(), recent[0].value.as_str()),
        ("1", "fresh")
    );
    assert!(recent[0].age < Duration::from_secs(60));
    assert_eq!(
        state.load("voice", None).await.unwrap().len(),
        1,
        "stale one deleted"
    );
}
