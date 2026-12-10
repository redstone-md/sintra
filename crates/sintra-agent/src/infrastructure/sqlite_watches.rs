//! Watches in the `watches` table of `sintra.db`.

use super::sqlite_db::{SqliteDb, StorageError, now_millis, storage};
use async_trait::async_trait;
use jiff::Timestamp;
use rusqlite::{OptionalExtension, params};
use sintra_scheduler::{Watch, WatchFilter, WatchId, WatchStore};
use sintra_shared::DomainError;

/// The table: searchable columns beside the watch as JSON. The JSON holds
/// request headers, which may carry a token; the file is owner-only.
pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS watches (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    owner TEXT NOT NULL,
    active INTEGER NOT NULL,
    watch TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS watches_active ON watches(active);
";

/// The [`WatchStore`] of `sintra.db`; get one from
/// [`SqliteHistory::watches`](super::sqlite_history::SqliteHistory::watches).
#[derive(Clone)]
pub struct SqliteWatches {
    db: SqliteDb,
}

impl SqliteWatches {
    pub(super) fn new(db: SqliteDb) -> Self {
        Self { db }
    }
}

fn encode(watch: &Watch) -> Result<String, StorageError> {
    serde_json::to_string(watch).map_err(|e| StorageError(format!("cannot encode a watch: {e}")))
}

/// A row's watch, or `None` with a warning when it no longer parses.
fn decode(id: i64, text: &str) -> Option<Watch> {
    match serde_json::from_str::<Watch>(text) {
        Ok(mut watch) => {
            watch.id = WatchId(id);
            Some(watch)
        }
        Err(error) => {
            tracing::warn!(id, %error, "skipping a watch that does not parse");
            None
        }
    }
}

#[async_trait]
impl WatchStore for SqliteWatches {
    async fn insert(&self, watch: Watch) -> Result<Watch, DomainError> {
        self.db
            .run(move |db| {
                db.execute(
                    "INSERT INTO watches (owner, active, watch, updated_at) VALUES (?1, ?2, ?3, ?4)",
                    params![
                        watch.owner.id.as_str(),
                        watch.is_active(),
                        encode(&watch)?,
                        now_millis()
                    ],
                )
                .map_err(storage("save a watch"))?;
                let mut watch = watch;
                watch.id = WatchId(db.last_insert_rowid());
                Ok(watch)
            })
            .await
    }

    async fn update(&self, watch: &Watch) -> Result<(), DomainError> {
        let watch = watch.clone();
        self.db
            .run(move |db| {
                db.execute(
                    "UPDATE watches SET active = ?2, watch = ?3, updated_at = ?4 WHERE id = ?1",
                    params![watch.id.0, watch.is_active(), encode(&watch)?, now_millis()],
                )
                .map(drop)
                .map_err(|e| storage("update a watch")(e).into())
            })
            .await
    }

    async fn get(&self, id: WatchId) -> Result<Option<Watch>, DomainError> {
        self.db
            .run(move |db| {
                let text: Option<String> = db
                    .query_row(
                        "SELECT watch FROM watches WHERE id = ?1",
                        params![id.0],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(storage("read a watch"))?;
                Ok(text.and_then(|text| decode(id.0, &text)))
            })
            .await
    }

    async fn list(&self, filter: &WatchFilter) -> Result<Vec<Watch>, DomainError> {
        let owner = filter.owner.as_ref().map(|p| p.as_str().to_owned());
        let active_only = filter.active_only;
        self.db
            .run(move |db| {
                let mut query = db
                    .prepare(
                        "SELECT id, watch FROM watches
                         WHERE (?1 = 0 OR active = 1) AND (?2 IS NULL OR owner = ?2)
                         ORDER BY id",
                    )
                    .map_err(storage("list watches"))?;
                let rows = query
                    .query_map(params![active_only, owner], |row| {
                        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
                    })
                    .map_err(storage("list watches"))?;
                let mut watches = Vec::new();
                for row in rows {
                    let (id, text) = row.map_err(storage("list watches"))?;
                    watches.extend(decode(id, &text));
                }
                Ok(watches)
            })
            .await
    }

    async fn prune(&self, before: Timestamp) -> Result<usize, DomainError> {
        self.db
            .run(move |db| {
                db.execute(
                    "DELETE FROM watches WHERE active = 0 AND updated_at < ?1",
                    params![before.as_millisecond()],
                )
                .map_err(|e| storage("prune watches")(e).into())
            })
            .await
    }
}
