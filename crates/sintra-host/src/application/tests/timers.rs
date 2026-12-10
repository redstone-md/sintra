//! Timer phrases and `/reminders` answered without the agent.

use super::host::{ACL, commands};
use super::{FakeChannel, message};
use crate::{ChannelDelivery, ChannelHost, ChannelRegistry};
use jiff::{SignedDuration, Timestamp};
use sintra_agent::{HistoryStore, SessionStore};
use sintra_identity::{Acl, ToolGate};
use sintra_scheduler::{MemoryJobs, Scheduler, SchedulerRunner, SchedulerSettings};
use std::sync::Arc;

#[tokio::test]
async fn a_typed_timer_is_set_listed_and_delivered_without_the_agent() {
    let acl = Acl::from_toml(ACL).unwrap();
    let history = Arc::new(SessionStore::new(8, 40));
    let channels = Arc::new(ChannelRegistry::new());
    let channel = FakeChannel::new("telegram");
    channels.insert(channel.clone());
    let scheduler = Arc::new(Scheduler::new(
        Arc::new(MemoryJobs::default()),
        Arc::new(ChannelDelivery::new(channels.clone())),
        ToolGate::new(acl.policy.clone()),
        acl.directory.clone(),
        SchedulerSettings::default(),
    ));
    let commands = commands(&acl, false, history.clone()).with_scheduler(scheduler.clone());
    let host = ChannelHost::new(Arc::new(commands), acl.directory, channels);

    host.handle(message("1", "100", "Поставь таймер на 5 минут"))
        .await;
    host.handle(message("1", "100", "/reminders")).await;
    // Masha's role has no timer.set in acl.toml.
    host.handle(message("3", "300", "таймер на минуту")).await;
    let texts = channel.texts();
    assert_eq!(
        texts[0],
        "Готово: таймер на 5 минут, сработает через 5 минут."
    );
    assert!(
        texts[1].starts_with("#1 таймер на 5 минут — осталось"),
        "{texts:?}"
    );
    assert_eq!(texts[2], "Вам это не разрешено.");
    assert!(
        history.history("telegram:100").await.unwrap().is_empty(),
        "no agent turn"
    );

    SchedulerRunner::new(scheduler, None)
        .tick(Timestamp::now() + SignedDuration::from_mins(5))
        .await;
    let sent = channel.sent.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        sent.conversation.as_str(),
        "100",
        "delivered where it was asked"
    );
    assert_eq!(sent.text, "Таймер на 5 минут закончился.");
}
