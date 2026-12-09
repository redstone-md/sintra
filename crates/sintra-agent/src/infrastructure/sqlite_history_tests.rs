//! SQLite history against a temporary file.

use crate::{HistoryStore, SqliteHistory};
use sintra_llm::{Message, Role};

fn turn(text: &str) -> Vec<Message> {
    vec![
        Message::text(Role::User, text),
        Message::text(Role::Assistant, format!("re: {text}")),
    ]
}

#[tokio::test]
async fn history_survives_reopening_and_old_sessions_are_pruned() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(SqliteHistory::FILE_NAME);
    {
        let store = SqliteHistory::open(&path, 2, 3).unwrap();
        let mut long = turn("a");
        long.extend(turn("b"));
        store.save("telegram:1", long).await.unwrap();
        store.save("telegram:2", turn("c")).await.unwrap();
    }
    let store = SqliteHistory::open(&path, 2, 3).unwrap();
    let kept = store.history("telegram:1").await.unwrap();
    assert_eq!(kept, turn("b"), "trimmed to start at a user message");

    store.save("telegram:3", turn("d")).await.unwrap();
    assert!(
        store.history("telegram:1").await.unwrap().is_empty(),
        "least recent is pruned"
    );
    assert_eq!(store.history("telegram:2").await.unwrap(), turn("c"));

    store.remove("telegram:2").await.unwrap();
    assert!(store.history("telegram:2").await.unwrap().is_empty());
}

#[tokio::test]
async fn channel_chats_never_evict_the_owners_sessions() {
    let dir = tempfile::tempdir().unwrap();
    let store = SqliteHistory::open(&dir.path().join(SqliteHistory::FILE_NAME), 2, 40).unwrap();
    store.save("dashboard:home", turn("mine")).await.unwrap();
    store.save("cli:work", turn("mine too")).await.unwrap();
    for chat in 0..5 {
        store
            .save(&format!("telegram:{chat}"), turn("x"))
            .await
            .unwrap();
    }
    assert_eq!(store.history("dashboard:home").await.unwrap(), turn("mine"));
    assert_eq!(store.history("cli:work").await.unwrap(), turn("mine too"));
    assert!(store.history("telegram:2").await.unwrap().is_empty());
    assert_eq!(store.history("telegram:4").await.unwrap(), turn("x"));
}

#[tokio::test]
async fn a_corrupt_row_is_dropped_instead_of_failing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(SqliteHistory::FILE_NAME);
    let store = SqliteHistory::open(&path, 8, 40).unwrap();
    store.save("discord:9", turn("a")).await.unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute("UPDATE sessions SET messages = '{not json'", [])
        .unwrap();
    assert!(store.history("discord:9").await.unwrap().is_empty());
    store.save("discord:9", turn("b")).await.unwrap();
    assert_eq!(store.history("discord:9").await.unwrap(), turn("b"));
}

#[cfg(unix)]
#[tokio::test]
async fn the_database_is_readable_by_its_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(SqliteHistory::FILE_NAME);
    std::fs::write(&path, b"").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let store = SqliteHistory::open(&path, 8, 40).unwrap();
    store.save("telegram:1", turn("a")).await.unwrap();
    for name in ["sintra.db", "sintra.db-wal", "sintra.db-shm"] {
        let mode = std::fs::metadata(dir.path().join(name))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "{name}");
    }
}
