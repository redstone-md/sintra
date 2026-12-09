//! Conversation history in an SQLite file, so chats survive a restart.

use crate::domain::history::{HistoryError, HistoryStore, trim_history};
use async_trait::async_trait;
use rusqlite::{Connection, OptionalExtension, params};
use sintra_llm::Message;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS sessions (
    key TEXT PRIMARY KEY,
    messages TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS sessions_updated_at ON sessions(updated_at);
";

/// How long a write waits for another process holding the database.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// One row per conversation: `messages` is the JSON of its `Vec<Message>`.
/// Every call runs on Tokio's blocking pool, so the async runtime never waits
/// for the disk.
#[derive(Clone)]
pub struct SqliteHistory {
    connection: Arc<Mutex<Connection>>,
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
        create_private(path)?;
        let connection = Connection::open(path).map_err(storage("open the database"))?;
        connection
            .busy_timeout(BUSY_TIMEOUT)
            .map_err(storage("set the busy timeout"))?;
        // WAL lets the dashboard read while a channel turn writes.
        connection
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(storage("enable WAL"))?;
        connection
            .pragma_update(None, "synchronous", "NORMAL")
            .map_err(storage("set synchronous"))?;
        connection
            .execute_batch(SCHEMA)
            .map_err(storage("create the schema"))?;
        for suffix in ["-wal", "-shm"] {
            let mut sidecar = path.as_os_str().to_owned();
            sidecar.push(suffix);
            restrict(Path::new(&sidecar))?;
        }
        Ok(Self {
            connection: Arc::new(Mutex::new(connection)),
            max_sessions: max_sessions.max(1),
            max_messages,
        })
    }

    async fn with_connection<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T, HistoryError> + Send + 'static,
    ) -> Result<T, HistoryError> {
        let connection = self.connection.clone();
        tokio::task::spawn_blocking(move || {
            let mut connection = connection.lock().unwrap_or_else(PoisonError::into_inner);
            work(&mut connection)
        })
        .await
        .map_err(|e| HistoryError::Storage(format!("history task failed: {e}")))?
    }
}

#[async_trait]
impl HistoryStore for SqliteHistory {
    async fn history(&self, key: &str) -> Result<Vec<Message>, HistoryError> {
        let key = key.to_owned();
        self.with_connection(move |db| {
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
        self.with_connection(move |db| {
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
            tx.commit().map_err(storage("commit a save"))
        })
        .await
    }

    async fn remove(&self, key: &str) -> Result<(), HistoryError> {
        let key = key.to_owned();
        self.with_connection(move |db| {
            db.execute("DELETE FROM sessions WHERE key = ?1", params![key])
                .map(drop)
                .map_err(storage("remove a session"))
        })
        .await
    }
}

/// Creates the database file readable by its owner only, or narrows an
/// existing one: it holds every conversation, tool results included.
fn create_private(path: &Path) -> Result<(), HistoryError> {
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
        .open(path)
        .map_err(|e| HistoryError::Storage(format!("cannot create the database: {e}")))?;
    restrict(path)
}

/// Sets owner-only permissions on `path` if it exists. SQLite gives its WAL
/// and shared-memory files the database's mode, but files left by an older
/// run may still be readable by others.
fn restrict(path: &Path) -> Result<(), HistoryError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.exists() {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(
                |e| HistoryError::Storage(format!("cannot restrict {}: {e}", path.display())),
            )?;
        }
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

fn storage(what: &'static str) -> impl Fn(rusqlite::Error) -> HistoryError {
    move |error| HistoryError::Storage(format!("cannot {what}: {error}"))
}
