//! Conversation history in an SQLite file, so chats survive a restart.

use super::sqlite_db::{SqliteDb, StorageError, now_millis, storage};
use super::sqlite_jobs::SqliteJobs;
use super::sqlite_memory::SqliteMemory;
use super::sqlite_recent::SqliteRecent;
use super::sqlite_state::SqliteState;
use super::sqlite_watches::SqliteWatches;
use crate::domain::history::{HistoryError, HistoryStore, trim_history};
use async_trait::async_trait;
use rusqlite::{OptionalExtension, params};
use sintra_llm::Message;
use std::path::{Path, PathBuf};

/// One row per conversation: `messages` is the JSON of its `Vec<Message>`.
/// Every call runs on Tokio's blocking pool, so the async runtime never waits
/// for the disk.
#[derive(Clone)]
pub struct SqliteHistory {
    db: SqliteDb,
    max_sessions: usize,
    max_messages: usize,
}

impl SqliteHistory {
    /// File name used beside `sintra.toml`.
    pub const FILE_NAME: &str = "sintra.db";

    /// The default database path for a configuration file.
    pub fn beside(config_path: &Path) -> PathBuf {
        config_path.with_file_name(Self::FILE_NAME)
    }

    /// Opens or creates the database. It keeps the `max_sessions` most
    /// recently updated conversations of each namespace (the key up to its
    /// first `:`, such as `dashboard` or `telegram`), each trimmed to
    /// `max_messages`, so a flood of channel chats never evicts the owner's.
    pub fn open(
        path: &Path,
        max_sessions: usize,
        max_messages: usize,
    ) -> Result<Self, HistoryError> {
        let db = SqliteDb::open(path)?;
        Ok(Self {
            db,
            max_sessions: max_sessions.max(1),
            max_messages,
        })
    }

    /// The runtime state store in the same file.
    pub fn state(&self) -> SqliteState {
        SqliteState::new(self.db.clone())
    }

    /// The long-term memory store in the same file.
    pub fn memory(&self) -> SqliteMemory {
        SqliteMemory::new(self.db.clone())
    }

    /// The log of each person's latest messages in the same file.
    pub fn recent(&self) -> SqliteRecent {
        SqliteRecent::new(self.db.clone())
    }

    /// The scheduler's job store in the same file.
    pub fn jobs(&self) -> SqliteJobs {
        SqliteJobs::new(self.db.clone())
    }

    /// The watch store in the same file.
    pub fn watches(&self) -> SqliteWatches {
        SqliteWatches::new(self.db.clone())
    }
}

#[async_trait]
impl HistoryStore for SqliteHistory {
    async fn history(&self, key: &str) -> Result<Vec<Message>, HistoryError> {
        let key = key.to_owned();
        self.db
            .run(move |db| {
                let raw: Option<String> = db
                    .query_row(
                        "SELECT messages FROM sessions WHERE key = ?1",
                        params![key],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(storage("read a session"))?;
                let Some(raw) = raw else {
                    return Ok(Vec::new());
                };
                match serde_json::from_str(&raw) {
                    Ok(messages) => Ok(messages),
                    Err(error) => {
                        // The row is useless; dropping it lets the conversation go on.
                        tracing::warn!(%key, %error, "dropping an unreadable chat history");
                        db.execute("DELETE FROM sessions WHERE key = ?1", params![key])
                            .map_err(storage("drop a corrupt session"))?;
                        Ok(Vec::new())
                    }
                }
            })
            .await
    }

    async fn save(&self, key: &str, mut history: Vec<Message>) -> Result<(), HistoryError> {
        trim_history(&mut history, self.max_messages);
        let json = serde_json::to_string(&history)
            .map_err(|e| HistoryError::Storage(format!("encode a session: {e}")))?;
        let namespace = key.split_inclusive(':').next().unwrap_or(key).to_owned();
        let namespace_chars = i64::try_from(namespace.chars().count()).unwrap_or(i64::MAX);
        let key = key.to_owned();
        let keep = i64::try_from(self.max_sessions).unwrap_or(i64::MAX);
        self.db
            .run(move |db| {
                let tx = db.transaction().map_err(storage("begin a save"))?;
                // Strictly increasing, so two saves in one millisecond still order.
                tx.execute(
                    "INSERT INTO sessions (key, messages, updated_at)
                 VALUES (?1, ?2, MAX(?3, COALESCE((SELECT MAX(updated_at) FROM sessions), 0) + 1))
                 ON CONFLICT(key) DO UPDATE
                 SET messages = excluded.messages, updated_at = excluded.updated_at",
                    params![key, json, now_millis()],
                )
                .map_err(storage("save a session"))?;
                // substr, not LIKE, so `_` and `%` in a key are not wildcards.
                tx.execute(
                    "DELETE FROM sessions WHERE substr(key, 1, ?2) = ?3 AND key NOT IN
                 (SELECT key FROM sessions WHERE substr(key, 1, ?2) = ?3
                  ORDER BY updated_at DESC LIMIT ?1)",
                    params![keep, namespace_chars, namespace],
                )
                .map_err(storage("prune old sessions"))?;
                tx.commit().map_err(|e| storage("commit a save")(e).into())
            })
            .await
    }

    async fn remove(&self, key: &str) -> Result<(), HistoryError> {
        let key = key.to_owned();
        self.db
            .run(move |db| {
                db.execute("DELETE FROM sessions WHERE key = ?1", params![key])
                    .map(drop)
                    .map_err(|e| storage("remove a session")(e).into())
            })
            .await
    }
}

impl From<StorageError> for HistoryError {
    fn from(error: StorageError) -> Self {
        Self::Storage(error.0)
    }
}
