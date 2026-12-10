//! Scheduler jobs in the `scheduled_jobs` table of `sintra.db`.

use super::sqlite_db::{SqliteDb, StorageError, now_millis, storage};
use async_trait::async_trait;
use jiff::Timestamp;
use rusqlite::{OptionalExtension, params};
use sintra_scheduler::{Job, JobFilter, JobId, JobStore};
use sintra_shared::DomainError;

/// The table: searchable columns beside the job as JSON.
pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS scheduled_jobs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    owner TEXT NOT NULL,
    recipient TEXT NOT NULL,
    active INTEGER NOT NULL,
    next_run INTEGER,
    job TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS scheduled_jobs_active ON scheduled_jobs(active, next_run);
";

/// The [`JobStore`] of `sintra.db`; get one from
/// [`SqliteHistory::jobs`](super::sqlite_history::SqliteHistory::jobs).
#[derive(Clone)]
pub struct SqliteJobs {
    db: SqliteDb,
}

impl SqliteJobs {
    pub(super) fn new(db: SqliteDb) -> Self {
        Self { db }
    }
}

fn encode(job: &Job) -> Result<String, StorageError> {
    serde_json::to_string(job).map_err(|e| StorageError(format!("cannot encode a job: {e}")))
}

/// A row's job, or `None` with a warning when it no longer parses.
fn decode(id: i64, text: &str) -> Option<Job> {
    match serde_json::from_str::<Job>(text) {
        Ok(mut job) => {
            job.id = JobId(id);
            Some(job)
        }
        Err(error) => {
            tracing::warn!(id, %error, "skipping a job that does not parse");
            None
        }
    }
}

#[async_trait]
impl JobStore for SqliteJobs {
    async fn insert(&self, job: Job) -> Result<Job, DomainError> {
        self.db
            .run(move |db| {
                db.execute(
                    "INSERT INTO scheduled_jobs (owner, recipient, active, next_run, job, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![
                        job.owner.id.as_str(),
                        job.recipient.as_str(),
                        job.is_active(),
                        job.next_run.map(Timestamp::as_millisecond),
                        encode(&job)?,
                        now_millis()
                    ],
                )
                .map_err(storage("save a job"))?;
                let mut job = job;
                job.id = JobId(db.last_insert_rowid());
                Ok(job)
            })
            .await
    }

    async fn update(&self, job: &Job) -> Result<(), DomainError> {
        let job = job.clone();
        self.db
            .run(move |db| {
                db.execute(
                    "UPDATE scheduled_jobs SET active = ?2, next_run = ?3, job = ?4, updated_at = ?5,
                     owner = ?6, recipient = ?7
                     WHERE id = ?1",
                    params![
                        job.id.0,
                        job.is_active(),
                        job.next_run.map(Timestamp::as_millisecond),
                        encode(&job)?,
                        now_millis(),
                        job.owner.id.as_str(),
                        job.recipient.as_str()
                    ],
                )
                .map(drop)
                .map_err(|e| storage("update a job")(e).into())
            })
            .await
    }

    async fn get(&self, id: JobId) -> Result<Option<Job>, DomainError> {
        self.db
            .run(move |db| {
                let text: Option<String> = db
                    .query_row(
                        "SELECT job FROM scheduled_jobs WHERE id = ?1",
                        params![id.0],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(storage("read a job"))?;
                Ok(text.and_then(|text| decode(id.0, &text)))
            })
            .await
    }

    async fn list(&self, filter: &JobFilter) -> Result<Vec<Job>, DomainError> {
        let person = filter.person.as_ref().map(|p| p.as_str().to_owned());
        let active_only = filter.active_only;
        self.db
            .run(move |db| {
                let mut query = db
                    .prepare(
                        "SELECT id, job FROM scheduled_jobs
                         WHERE (?1 = 0 OR active = 1)
                           AND (?2 IS NULL OR owner = ?2 OR recipient = ?2)
                         ORDER BY id",
                    )
                    .map_err(storage("list jobs"))?;
                let rows = query
                    .query_map(params![active_only, person], |row| {
                        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
                    })
                    .map_err(storage("list jobs"))?;
                let mut jobs = Vec::new();
                for row in rows {
                    let (id, text) = row.map_err(storage("list jobs"))?;
                    jobs.extend(decode(id, &text));
                }
                Ok(jobs)
            })
            .await
    }

    async fn prune(&self, before: Timestamp) -> Result<usize, DomainError> {
        self.db
            .run(move |db| {
                db.execute(
                    "DELETE FROM scheduled_jobs WHERE active = 0 AND updated_at < ?1",
                    params![before.as_millisecond()],
                )
                .map_err(|e| storage("prune jobs")(e).into())
            })
            .await
    }
}
