//! What happens to jobs that fell due while Sintra was down.

use super::{requester, scheduler};
use crate::application::runner::SchedulerRunner;
use crate::application::service::Plan;
use crate::domain::job::{JobKind, JobState};
use crate::domain::ports::JobStore;
use crate::domain::schedule::Schedule;
use crate::domain::target::DeliverTo;
use crate::domain::zone::Zone;
use jiff::{SignedDuration, Timestamp};

fn reminder(text: &str, schedule: Schedule) -> Plan {
    Plan {
        kind: JobKind::Reminder { text: text.into() },
        schedule,
        zone: Zone::parse("Europe/Moscow").unwrap(),
        deliver_to: DeliverTo::Here,
        recipient: None,
    }
}

#[tokio::test]
async fn after_a_restart_late_jobs_fire_within_grace_and_older_ones_are_missed() {
    let (scheduler, recorder, store) = scheduler();
    let alex = requester("alex", "telegram", "100", "100", false);
    let start = Timestamp::now();
    let soon = start + SignedDuration::from_mins(1);
    let fresh = scheduler
        .create(&alex, reminder("воды", Schedule::Once { at: soon }))
        .await
        .unwrap();
    let stale = scheduler
        .create(&alex, reminder("хлеб", Schedule::Once { at: soon }))
        .await
        .unwrap();
    let daily = scheduler
        .create(
            &alex,
            reminder("витамины", Schedule::cron("0 8 * * *").unwrap()),
        )
        .await
        .unwrap();
    // The process was down: one reminder is 2 minutes late, the other two
    // and the daily one an hour.
    let mut late = store.get(stale.id).await.unwrap().unwrap();
    late.next_run = Some(start - SignedDuration::from_hours(1));
    store.update(&late).await.unwrap();
    let mut daily_late = store.get(daily.id).await.unwrap().unwrap();
    daily_late.next_run = Some(start - SignedDuration::from_hours(1));
    store.update(&daily_late).await.unwrap();

    let runner = SchedulerRunner::new(scheduler.clone(), None);
    let next = runner.tick(soon + SignedDuration::from_mins(2)).await;

    let state = |id| {
        let store = store.clone();
        async move { store.get(id).await.unwrap().unwrap() }
    };
    assert_eq!(state(fresh.id).await.state, JobState::Done);
    assert_eq!(state(stale.id).await.state, JobState::Missed);
    let daily_now = state(daily.id).await;
    assert_eq!(daily_now.state, JobState::Active);
    assert!(
        daily_now.next_run.unwrap() > soon,
        "missed daily runs are skipped"
    );
    assert_eq!(next, daily_now.next_run);
    let texts: Vec<String> = recorder.sent().into_iter().map(|(_, text)| text).collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(texts.contains(&"Напоминаю: воды".to_owned()));
    assert!(
        texts
            .iter()
            .any(|t| t.starts_with("Пропущено") && t.contains("хлеб"))
    );
}
