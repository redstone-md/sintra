//! Each person's latest messages across conversations, in the
//! `recent_messages` table of `sintra.db`: the history rows are JSON per
//! conversation with no person column, so they cannot answer "what did this
//! person say elsewhere".

use super::sqlite_db::{SqliteDb, storage};
use async_trait::async_trait;
use rusqlite::{Row, params};
use sintra_memory::{Here, RecentLog, RecentMessage, Speaker};
use sintra_shared::{DomainError, PrincipalId};

/// The table; rows older than a week are dropped on every append.
pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS recent_messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    person TEXT NOT NULL,
    place TEXT NOT NULL,
    voice INTEGER NOT NULL,
    private INTEGER NOT NULL,
    speaker TEXT NOT NULL,
    text TEXT NOT NULL,
    at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS recent_messages_person_at ON recent_messages(person, at);
CREATE INDEX IF NOT EXISTS recent_messages_place ON recent_messages(place);
";

const COLUMNS: &str = "place, voice, private, speaker, text, at";

/// The [`RecentLog`] of `sintra.db`; get one from
/// [`SqliteHistory::recent`](super::sqlite_history::SqliteHistory::recent).
#[derive(Clone)]
pub struct SqliteRecent {
    db: SqliteDb,
}

impl SqliteRecent {
    pub(super) fn new(db: SqliteDb) -> Self {
        Self { db }
    }
}

fn message(row: &Row<'_>) -> rusqlite::Result<RecentMessage> {
    let speaker: String = row.get(3)?;
    Ok(RecentMessage {
        place: row.get(0)?,
        voice: row.get(1)?,
        private: row.get(2)?,
        speaker: Speaker::parse(&speaker),
        text: row.get(4)?,
        at: row.get(5)?,
    })
}

#[async_trait]
impl RecentLog for SqliteRecent {
    async fn append(
        &self,
        person: &PrincipalId,
        messages: &[RecentMessage],
        expire_before: i64,
    ) -> Result<(), DomainError> {
        let person = person.as_str().to_owned();
        let messages = messages.to_vec();
        self.db
            .run(move |db| {
                let tx = db.transaction().map_err(storage("begin a log append"))?;
                tx.execute(
                    "DELETE FROM recent_messages WHERE at < ?1",
                    params![expire_before],
                )
                .map_err(storage("expire logged messages"))?;
                for m in &messages {
                    tx.execute(
                        &format!(
                            "INSERT INTO recent_messages (person, {COLUMNS})
                             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"
                        ),
                        params![
                            person,
                            m.place,
                            m.voice,
                            m.private,
                            m.speaker.as_str(),
                            m.text,
                            m.at
                        ],
                    )
                    .map_err(storage("log a message"))?;
                }
                tx.commit()
                    .map_err(|e| storage("commit a log append")(e).into())
            })
            .await
    }

    async fn recent(
        &self,
        person: &PrincipalId,
        here: &Here,
        since: i64,
        limit: usize,
    ) -> Result<Vec<RecentMessage>, DomainError> {
        let person = person.as_str().to_owned();
        // substr, not LIKE, so `_` and `%` in a key are not wildcards.
        let (filter, value) = match here {
            Here::Conversation(key) => ("place != ?2", key.clone()),
            Here::Namespace(namespace) => (
                "substr(place, 1, length(?2)) != ?2",
                format!("{namespace}:"),
            ),
        };
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        self.db
            .run(move |db| {
                let mut query = db
                    .prepare(&format!(
                        "SELECT {COLUMNS} FROM recent_messages
                         WHERE person = ?1 AND {filter} AND at >= ?3
                         ORDER BY at DESC, id DESC LIMIT ?4"
                    ))
                    .map_err(storage("read logged messages"))?;
                let rows = query
                    .query_map(params![person, value, since, limit], message)
                    .map_err(storage("read logged messages"))?;
                rows.collect::<Result<Vec<_>, _>>()
                    .map_err(|e| storage("read logged messages")(e).into())
            })
            .await
    }

    async fn forget_place(&self, place: &str) -> Result<(), DomainError> {
        let place = place.to_owned();
        self.db
            .run(move |db| {
                db.execute(
                    "DELETE FROM recent_messages WHERE place = ?1",
                    params![place],
                )
                .map(drop)
                .map_err(|e| storage("forget logged messages")(e).into())
            })
            .await
    }
}
