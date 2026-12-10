//! Long-term memory in the `memory_facts` and `memory_profiles` tables of
//! `sintra.db`, with an FTS5 index for recall.

use super::sqlite_db::{SqliteDb, StorageError, now_millis, storage};
use async_trait::async_trait;
use rusqlite::{Connection, OptionalExtension, Row, params};
use sintra_memory::{Fact, FactId, FactSource, MemoryStore, NewFact, PersonSummary, Profile};
use sintra_shared::{DomainError, PrincipalId};

const COLUMNS: &str = "id, key, text, source, pinned, created_at, updated_at";

/// The [`MemoryStore`] of `sintra.db`; get one from
/// [`SqliteHistory::memory`](super::sqlite_history::SqliteHistory::memory).
#[derive(Clone)]
pub struct SqliteMemory {
    db: SqliteDb,
}

impl SqliteMemory {
    pub(super) fn new(db: SqliteDb) -> Self {
        Self { db }
    }
}

fn fact(row: &Row<'_>) -> rusqlite::Result<Fact> {
    let source: String = row.get(3)?;
    Ok(Fact {
        id: row.get(0)?,
        key: row.get(1)?,
        text: row.get(2)?,
        source: FactSource::parse(&source),
        pinned: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

fn folded(text: &str) -> String {
    sintra_memory::domain::terms::words(text).join(" ")
}

fn select(db: &Connection, person: &str, id: FactId) -> Result<Option<Fact>, StorageError> {
    db.query_row(
        &format!("SELECT {COLUMNS} FROM memory_facts WHERE person = ?1 AND id = ?2"),
        params![person, id],
        fact,
    )
    .optional()
    .map_err(storage("read a fact"))
}

#[async_trait]
impl MemoryStore for SqliteMemory {
    async fn facts(&self, person: &PrincipalId) -> Result<Vec<Fact>, DomainError> {
        let person = person.as_str().to_owned();
        self.db
            .run(move |db| {
                let mut query = db
                    .prepare(&format!(
                        "SELECT {COLUMNS} FROM memory_facts WHERE person = ?1 ORDER BY id"
                    ))
                    .map_err(storage("read facts"))?;
                let rows = query
                    .query_map(params![person], fact)
                    .map_err(storage("read facts"))?;
                rows.collect::<Result<Vec<_>, _>>()
                    .map_err(|e| storage("read facts")(e).into())
            })
            .await
    }

    async fn search(
        &self,
        person: &PrincipalId,
        terms: &[String],
        limit: usize,
    ) -> Result<Vec<Fact>, DomainError> {
        if terms.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        // Terms are runs of letters and digits, so quoting cannot break out.
        let query = terms
            .iter()
            .map(|t| format!("\"{t}\"*"))
            .collect::<Vec<_>>()
            .join(" OR ");
        let person = person.as_str().to_owned();
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        self.db
            .run(move |db| {
                let mut statement = db
                    .prepare(
                        "SELECT f.id, f.key, f.text, f.source, f.pinned, f.created_at, f.updated_at
                         FROM memory_facts_fts JOIN memory_facts f ON f.id = memory_facts_fts.rowid
                         WHERE memory_facts_fts MATCH ?1 AND f.person = ?2
                         ORDER BY bm25(memory_facts_fts), f.updated_at DESC LIMIT ?3",
                    )
                    .map_err(storage("search facts"))?;
                let rows = statement
                    .query_map(params![query, person, limit], fact)
                    .map_err(storage("search facts"))?;
                rows.collect::<Result<Vec<_>, _>>()
                    .map_err(|e| storage("search facts")(e).into())
            })
            .await
    }

    async fn insert(&self, person: &PrincipalId, new: &NewFact) -> Result<Fact, DomainError> {
        let (person, new) = (person.as_str().to_owned(), new.clone());
        self.db
            .run(move |db| {
                let now = now_millis();
                db.execute(
                    "INSERT INTO memory_facts
                     (person, key, text, terms, source, pinned, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
                    params![
                        person,
                        new.key,
                        new.text,
                        folded(&new.text),
                        new.source.as_str(),
                        new.pinned,
                        now
                    ],
                )
                .map_err(storage("save a fact"))?;
                let id = db.last_insert_rowid();
                select(db, &person, id)?
                    .ok_or_else(|| StorageError("the saved fact is missing".into()).into())
            })
            .await
    }

    async fn update(
        &self,
        person: &PrincipalId,
        id: FactId,
        new: &NewFact,
    ) -> Result<Option<Fact>, DomainError> {
        let (person, new) = (person.as_str().to_owned(), new.clone());
        self.db
            .run(move |db| {
                let changed = db
                    .execute(
                        "UPDATE memory_facts
                         SET key = ?3, text = ?4, terms = ?5, source = ?6, pinned = ?7,
                             updated_at = ?8
                         WHERE person = ?1 AND id = ?2",
                        params![
                            person,
                            id,
                            new.key,
                            new.text,
                            folded(&new.text),
                            new.source.as_str(),
                            new.pinned,
                            now_millis()
                        ],
                    )
                    .map_err(storage("update a fact"))?;
                if changed == 0 {
                    return Ok(None);
                }
                select(db, &person, id).map_err(DomainError::from)
            })
            .await
    }

    async fn remove(&self, person: &PrincipalId, id: FactId) -> Result<bool, DomainError> {
        let person = person.as_str().to_owned();
        self.db
            .run(move |db| {
                db.execute(
                    "DELETE FROM memory_facts WHERE person = ?1 AND id = ?2",
                    params![person, id],
                )
                .map(|n| n > 0)
                .map_err(|e| storage("delete a fact")(e).into())
            })
            .await
    }

    async fn profile(&self, person: &PrincipalId) -> Result<Profile, DomainError> {
        let person = person.as_str().to_owned();
        let text: Option<String> = self
            .db
            .run(move |db| {
                db.query_row(
                    "SELECT profile FROM memory_profiles WHERE person = ?1",
                    params![person],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|e| DomainError::from(storage("read a profile")(e)))
            })
            .await?;
        Ok(match text {
            None => Profile::default(),
            Some(text) => serde_json::from_str(&text).unwrap_or_else(|error| {
                tracing::warn!(%error, "ignoring a profile that does not parse");
                Profile::default()
            }),
        })
    }

    async fn save_profile(
        &self,
        person: &PrincipalId,
        profile: &Profile,
    ) -> Result<(), DomainError> {
        let person = person.as_str().to_owned();
        let value = (!profile.is_empty())
            .then(|| serde_json::to_string(profile))
            .transpose()
            .map_err(|_| DomainError::unavailable("cannot encode the profile"))?;
        self.db
            .run(move |db| {
                let result = match value {
                    None => db.execute(
                        "DELETE FROM memory_profiles WHERE person = ?1",
                        params![person],
                    ),
                    Some(value) => db.execute(
                        "INSERT INTO memory_profiles (person, profile, updated_at)
                         VALUES (?1, ?2, ?3)
                         ON CONFLICT(person) DO UPDATE
                         SET profile = excluded.profile, updated_at = excluded.updated_at",
                        params![person, value, now_millis()],
                    ),
                };
                result
                    .map(drop)
                    .map_err(|e| storage("save a profile")(e).into())
            })
            .await
    }

    async fn people(&self) -> Result<Vec<PersonSummary>, DomainError> {
        self.db
            .run(|db| {
                let mut query = db
                    .prepare(
                        "SELECT person, SUM(facts), MAX(profile) FROM (
                             SELECT person, COUNT(*) AS facts, 0 AS profile
                             FROM memory_facts GROUP BY person
                             UNION ALL
                             SELECT person, 0, 1 FROM memory_profiles
                         ) GROUP BY person ORDER BY person",
                    )
                    .map_err(storage("list people"))?;
                let rows = query
                    .query_map([], |row| {
                        let facts: i64 = row.get(1)?;
                        Ok(PersonSummary {
                            id: PrincipalId::new(row.get::<_, String>(0)?),
                            facts: usize::try_from(facts).unwrap_or(0),
                            has_profile: row.get::<_, i64>(2)? == 1,
                        })
                    })
                    .map_err(storage("list people"))?;
                rows.collect::<Result<Vec<_>, _>>()
                    .map_err(|e| storage("list people")(e).into())
            })
            .await
    }
}
