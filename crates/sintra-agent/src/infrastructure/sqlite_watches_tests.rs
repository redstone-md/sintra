//! The watch table against a temporary file.

use crate::SqliteHistory;
use jiff::{SignedDuration, Timestamp};
use sintra_scheduler::{
    Extract, Observed, Owner, Source, Spot, Watch, WatchFilter, WatchId, WatchState, WatchStore,
};
use sintra_shared::{Locale, PrincipalId};

fn watch(owner: &str) -> Watch {
    let now = Timestamp::now();
    let auth = [("authorization".to_owned(), "Bearer t".to_owned())];
    Watch {
        id: WatchId(0),
        owner: Owner {
            id: PrincipalId::new(owner),
            roles: vec!["owner".into()],
        },
        label: "board".into(),
        source: Source::new(
            "https://a.example/state",
            auth,
            Extract::Json("/rev".into()),
        )
        .unwrap(),
        instruction: "say it".into(),
        spot: Spot::default(),
        locale: Locale::En,
        audience: 1,
        interval_seconds: 10,
        created_at: now,
        expires_at: now + SignedDuration::from_hours(2),
        next_check: Some(now),
        last_check: None,
        last_change: None,
        value: Some(Observed::of("1")),
        changes: 0,
        failures: 0,
        last_error: None,
        state: WatchState::Active,
    }
}

#[tokio::test]
async fn watches_survive_reopening_with_their_headers() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(SqliteHistory::FILE_NAME);
    let (first, second) = {
        let watches = SqliteHistory::open(&path, 8, 40).unwrap().watches();
        let first = watches.insert(watch("alex")).await.unwrap();
        let mut second = watches.insert(watch("sam")).await.unwrap();
        second.finish(WatchState::Cancelled);
        watches.update(&second).await.unwrap();
        (first, second)
    };
    let watches = SqliteHistory::open(&path, 8, 40).unwrap().watches();
    let read = watches.get(first.id).await.unwrap().unwrap();
    assert_eq!(read, first);
    assert_eq!(read.source.headers["authorization"].expose(), "Bearer t");
    let active = WatchFilter {
        owner: None,
        active_only: true,
    };
    assert_eq!(watches.list(&active).await.unwrap(), [first]);
    let sams = WatchFilter {
        owner: Some(PrincipalId::new("sam")),
        active_only: false,
    };
    assert_eq!(watches.list(&sams).await.unwrap(), [second]);
}
