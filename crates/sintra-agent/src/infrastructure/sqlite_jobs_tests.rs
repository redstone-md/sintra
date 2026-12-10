//! The job table against a temporary file.

use crate::SqliteHistory;
use jiff::{SignedDuration, Timestamp};
use sintra_scheduler::{
    DeliverTo, Job, JobFilter, JobId, JobKind, JobState, JobStore, Owner, Schedule, Spot, Zone,
};
use sintra_shared::{Locale, PrincipalId};

fn reminder(owner: &str) -> Job {
    let now = Timestamp::now();
    Job {
        id: JobId(0),
        owner: Owner {
            id: PrincipalId::new(owner),
            roles: vec!["owner".into()],
        },
        recipient: PrincipalId::new(owner),
        kind: JobKind::Reminder {
            text: "bread".into(),
        },
        schedule: Schedule::Once {
            at: now + SignedDuration::from_hours(1),
        },
        zone: Zone::parse("Europe/Moscow").unwrap(),
        spot: Spot::default(),
        deliver_to: DeliverTo::Dm,
        locale: Locale::En,
        audience: 1,
        created_at: now,
        next_run: Some(now + SignedDuration::from_hours(1)),
        last_run: None,
        state: JobState::Active,
    }
}

#[tokio::test]
async fn jobs_survive_reopening_and_filter_by_person_and_state() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(SqliteHistory::FILE_NAME);
    let (first, second) = {
        let jobs = SqliteHistory::open(&path, 8, 40).unwrap().jobs();
        let first = jobs.insert(reminder("alex")).await.unwrap();
        let mut second = jobs.insert(reminder("sam")).await.unwrap();
        second.finish(JobState::Cancelled);
        jobs.update(&second).await.unwrap();
        (first, second)
    };
    let jobs = SqliteHistory::open(&path, 8, 40).unwrap().jobs();
    assert_eq!(jobs.get(first.id).await.unwrap(), Some(first.clone()));
    let active = jobs
        .list(&JobFilter {
            person: None,
            active_only: true,
        })
        .await
        .unwrap();
    assert_eq!(active, [first]);
    let sams = jobs
        .list(&JobFilter {
            person: Some(PrincipalId::new("sam")),
            active_only: false,
        })
        .await
        .unwrap();
    assert_eq!(sams, [second]);
}
