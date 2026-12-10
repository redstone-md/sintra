//! Runtime state in the `runtime_state` table of `sintra.db`, beside the
//! conversation history.

use super::sqlite_db::{SqliteDb, StorageError, now_millis, storage};
use async_trait::async_trait;
use rusqlite::params;
use sintra_shared::{DomainError, SavedState, StateStore};
use std::time::Duration;

/// The [`StateStore`] of `sintra.db`; get one from
/// [`SqliteHistory::state`](super::sqlite_history::SqliteHistory::state).
#[derive(Clone)]
pub struct SqliteState {
    db: SqliteDb,
}

impl SqliteState {
    pub(super) fn new(db: SqliteDb) -> Self {
        Self { db }
    }
}

impl From<StorageError> for DomainError {
    fn from(error: StorageError) -> Self {
        DomainError::unavailable(error.0)
    }
}

fn millis(duration: Duration) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

#[async_trait]
impl StateStore for SqliteState {
    async fn load(
        &self,
        scope: &str,
        max_age: Option<Duration>,
    ) -> Result<Vec<SavedState>, DomainError> {
        let scope = scope.to_owned();
        self.db
            .run(move |db| {
                let now = now_millis();
                if let Some(max_age) = max_age {
                    db.execute(
                        "DELETE FROM runtime_state WHERE scope = ?1 AND updated_at < ?2",
                        params![scope, now.saturating_sub(millis(max_age))],
                    )
                    .map_err(storage("drop stale state"))?;
                }
                let mut query = db
                    .prepare(
                        "SELECT key, value, updated_at FROM runtime_state
                         WHERE scope = ?1 ORDER BY key",
                    )
                    .map_err(storage("read state"))?;
                let rows = query
                    .query_map(params![scope], |row| {
                        let saved: i64 = row.get(2)?;
                        Ok(SavedState {
                            key: row.get(0)?,
                            value: row.get(1)?,
                            age: Duration::from_millis(
                                u64::try_from(now.saturating_sub(saved)).unwrap_or(0),
                            ),
                        })
                    })
                    .map_err(storage("read state"))?;
                rows.collect::<Result<Vec<_>, _>>()
                    .map_err(|e| storage("read state")(e).into())
            })
            .await
    }

    async fn save(&self, scope: &str, key: &str, value: String) -> Result<(), DomainError> {
        let (scope, key) = (scope.to_owned(), key.to_owned());
        self.db
            .run(move |db| {
                db.execute(
                    "INSERT INTO runtime_state (scope, key, value, updated_at)
                     VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT(scope, key) DO UPDATE
                     SET value = excluded.value, updated_at = excluded.updated_at",
                    params![scope, key, value, now_millis()],
                )
                .map(drop)
                .map_err(|e| storage("save state")(e).into())
            })
            .await
    }

    async fn remove(&self, scope: &str, key: &str) -> Result<(), DomainError> {
        let (scope, key) = (scope.to_owned(), key.to_owned());
        self.db
            .run(move |db| {
                db.execute(
                    "DELETE FROM runtime_state WHERE scope = ?1 AND key = ?2",
                    params![scope, key],
                )
                .map(drop)
                .map_err(|e| storage("remove state")(e).into())
            })
            .await
    }
}
