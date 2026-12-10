//! The `sintra.db` connection that the history and the runtime state share.

use rusqlite::Connection;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Tables of every store in the file. `IF NOT EXISTS` lets an older database
/// gain the tables added since it was created.
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS sessions (
    key TEXT PRIMARY KEY,
    messages TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS sessions_updated_at ON sessions(updated_at);
CREATE TABLE IF NOT EXISTS runtime_state (
    scope TEXT NOT NULL,
    key TEXT NOT NULL,
    value TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (scope, key)
);
";

/// How long a write waits for another process holding the database.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// A storage failure; the message names the operation, never the content.
#[derive(Debug)]
pub(crate) struct StorageError(pub String);

/// One connection to the database file. Every call runs on Tokio's blocking
/// pool, so the async runtime never waits for the disk. Cheap to clone.
#[derive(Clone)]
pub(crate) struct SqliteDb {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteDb {
    /// Opens or creates the database, readable by its owner only.
    pub(crate) fn open(path: &Path) -> Result<Self, StorageError> {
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
        for schema in [
            SCHEMA,
            super::sqlite_jobs::SCHEMA,
            super::sqlite_memory_schema::SCHEMA,
            super::sqlite_recent::SCHEMA,
            super::sqlite_watches::SCHEMA,
        ] {
            connection
                .execute_batch(schema)
                .map_err(storage("create the schema"))?;
        }
        for suffix in ["-wal", "-shm"] {
            let mut sidecar = path.as_os_str().to_owned();
            sidecar.push(suffix);
            restrict(Path::new(&sidecar))?;
        }
        Ok(Self {
            connection: Arc::new(Mutex::new(connection)),
        })
    }

    /// Runs `work` with the connection on the blocking pool.
    pub(crate) async fn run<T, E>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T, E> + Send + 'static,
    ) -> Result<T, E>
    where
        T: Send + 'static,
        E: From<StorageError> + Send + 'static,
    {
        let connection = self.connection.clone();
        tokio::task::spawn_blocking(move || {
            let mut connection = connection.lock().unwrap_or_else(PoisonError::into_inner);
            work(&mut connection)
        })
        .await
        .map_err(|e| E::from(StorageError(format!("database task failed: {e}"))))?
    }
}

/// Creates the database file readable by its owner only, or narrows an
/// existing one: it holds every conversation, tool results included.
fn create_private(path: &Path) -> Result<(), StorageError> {
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
        .open(path)
        .map_err(|e| StorageError(format!("cannot create the database: {e}")))?;
    restrict(path)
}

/// Sets owner-only permissions on `path` if it exists. SQLite gives its WAL
/// and shared-memory files the database's mode, but files left by an older
/// run may still be readable by others.
fn restrict(path: &Path) -> Result<(), StorageError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.exists() {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| StorageError(format!("cannot restrict {}: {e}", path.display())))?;
        }
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

/// Milliseconds since the Unix epoch, the time format of every table.
pub(crate) fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Maps a SQLite error to a [`StorageError`] naming `what` failed.
pub(crate) fn storage(what: &'static str) -> impl Fn(rusqlite::Error) -> StorageError {
    move |error| StorageError(format!("cannot {what}: {error}"))
}
