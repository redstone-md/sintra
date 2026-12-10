//! Where messages go, and what the ACL refuses.

use super::{requester, scheduler};
use crate::application::runner::SchedulerRunner;
use crate::application::service::Plan;
use crate::application::timers::TimerAction;
use crate::domain::error::ScheduleError;
use crate::domain::job::JobKind;
use crate::domain::schedule::Schedule;
use crate::domain::target::{DeliverTo, Route};
use jiff::{SignedDuration, Timestamp};
use sintra_shared::{ChannelId, PrincipalId};

#[tokio::test]
async fn a_spoken_timer_falls_back_to_a_direct_message_when_the_room_is_gone() {
    let (scheduler, recorder, _) = scheduler();
    let alex = requester("alex", "discord", "555", "200", true);
    let reply = scheduler
        .timer(
            &alex,
            TimerAction::Set {
                seconds: 300,
                name: Some("паста".into()),
            },
        )
        .await;
    assert!(reply.contains("таймер «паста»"), "{reply}");
    let left = scheduler.timer(&alex, TimerAction::Remaining).await;
    assert!(left.starts_with("Таймер «паста»: осталось"), "{left}");

    let runner = SchedulerRunner::new(scheduler.clone(), None);
    runner
        .tick(Timestamp::now() + SignedDuration::from_mins(5))
        .await;
    assert_eq!(
        recorder.sent(),
        [(
            Route::Direct {
                channel: ChannelId::new("discord"),
                user: "200".into()
            },
            "Таймер «паста» закончился.".to_owned()
        )]
    );
}

#[tokio::test]
async fn the_acl_limits_timers_and_reminders_for_other_people() {
    let (scheduler, _, _) = scheduler();
    let sam = requester("sam", "telegram", "300", "300", false);
    // Members may use reminder.* only, so the timer phrase is refused.
    let refused = scheduler
        .timer(
            &sam,
            TimerAction::Set {
                seconds: 60,
                name: None,
            },
        )
        .await;
    assert_eq!(refused, "Вам это не разрешено.");
    let for_alex = Plan {
        kind: JobKind::Reminder {
            text: "позвонить".into(),
        },
        schedule: Schedule::Once {
            at: Timestamp::now() + SignedDuration::from_hours(1),
        },
        zone: scheduler.zone_for(&sam, None).unwrap(),
        deliver_to: DeliverTo::Dm,
        recipient: Some(PrincipalId::new("alex")),
    };
    let error = scheduler.create(&sam, for_alex.clone()).await.unwrap_err();
    assert!(matches!(error, ScheduleError::Forbidden(_)), "{error:?}");
    let alex = requester("alex", "telegram", "100", "100", false);
    let job = scheduler.create(&alex, for_alex).await.unwrap();
    assert_eq!(job.recipient.as_str(), "alex");
    let discord_for_sam = scheduler.send(&sam, "discord", "hi").await.unwrap_err();
    assert!(matches!(discord_for_sam, ScheduleError::Invalid(_)));
}
