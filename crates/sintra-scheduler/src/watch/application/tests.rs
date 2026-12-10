//! Watches against a scripted source and a recorder of turns.

use crate::watch::application::runner::WatchRunner;
use crate::watch::application::service::{WatchPlan, Watcher};
use crate::watch::application::settings::WatchSettings;
use crate::watch::domain::ports::{WatchRun, WatchSource, WatchTurns};
use crate::watch::domain::source::{Extract, Source};
use crate::watch::domain::watch::WatchState;
use crate::watch::infrastructure::memory::MemoryWatches;
use crate::{Requester, WatchError};
use async_trait::async_trait;
use jiff::{SignedDuration, Timestamp};
use sintra_identity::{Acl, Assurance, Principal, Role};
use sintra_shared::{ChannelId, ConversationId, DomainError, Locale, Origin, PrincipalId};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Answers with the value set last, or fails when it is `None`.
#[derive(Default)]
struct Page(Mutex<Option<String>>);

impl Page {
    fn set(&self, value: Option<&str>) {
        *self.0.lock().unwrap() = value.map(str::to_owned);
    }
}

#[async_trait]
impl WatchSource for Page {
    async fn read(&self, _: &Source) -> Result<String, DomainError> {
        self.0
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| DomainError::unavailable("the page answered with HTTP status 502"))
    }
}

#[derive(Default)]
struct Turns(Mutex<Vec<WatchRun>>);

#[async_trait]
impl WatchTurns for Turns {
    async fn start(&self, run: WatchRun) -> Result<(), DomainError> {
        self.0.lock().unwrap().push(run);
        Ok(())
    }
}

struct Setup {
    watcher: Arc<Watcher>,
    page: Arc<Page>,
    turns: Arc<Turns>,
    runner: WatchRunner,
}

fn setup() -> Setup {
    // The member role in acl.toml is newer than the one saved with the watch.
    let acl = Acl::from_toml(
        "[[people]]\nid = \"alex\"\nroles = [\"owner\", \"player\"]\naccounts = [\"discord:7\"]\n",
    )
    .unwrap();
    let page = Arc::new(Page::default());
    page.set(Some("{\"revision\":1}"));
    let turns = Arc::new(Turns::default());
    let watcher = Arc::new(Watcher::new(
        Arc::new(MemoryWatches::default()),
        page.clone(),
        acl.directory,
        WatchSettings::default(),
    ));
    let runner = WatchRunner::new(watcher.clone(), turns.clone());
    Setup {
        watcher,
        page,
        turns,
        runner,
    }
}

/// Alex, speaking in a Discord voice room with two people.
fn alex() -> Requester {
    Requester {
        principal: Principal {
            id: PrincipalId::new("alex"),
            roles: vec![Role::new("owner")],
            locale: Locale::Ru,
        },
        assurance: Assurance::Account,
        audience: 2,
        origin: Some(Origin {
            channel: ChannelId::new("discord"),
            conversation: ConversationId::new("room-1"),
            sender: "7".into(),
            voice: Some("voice:1:2:7".into()),
        }),
    }
}

fn plan(interval: u64, lifetime: u64) -> WatchPlan {
    WatchPlan {
        label: "chess board".into(),
        source: Source::new(
            "https://chess.example/api/rooms/X/state",
            [],
            Extract::Json("/match/revision".into()),
        )
        .unwrap(),
        instruction: "announce my move".into(),
        interval: Some(Duration::from_secs(interval)),
        lifetime: Some(Duration::from_secs(lifetime)),
    }
}

fn after(seconds: i64) -> Timestamp {
    Timestamp::now() + SignedDuration::from_secs(seconds)
}

#[tokio::test]
async fn a_change_starts_a_turn_where_it_was_asked_as_its_creator() {
    let s = setup();
    let watch = s.watcher.create(&alex(), plan(1, 3600)).await.unwrap();
    assert_eq!(watch.interval_seconds, 10, "raised to min_interval");

    s.runner.tick(after(11)).await;
    assert!(
        s.turns.0.lock().unwrap().is_empty(),
        "the baseline is no change"
    );

    s.page.set(Some("{\"revision\":2}"));
    s.runner.tick(after(22)).await;
    let runs = s.turns.0.lock().unwrap().clone();
    assert_eq!(runs.len(), 1);
    let run = &runs[0];
    assert_eq!(run.principal.id.as_str(), "alex");
    assert!(
        run.principal.has_role("player"),
        "roles read again from acl.toml"
    );
    assert_eq!(run.audience, 2);
    let origin = run.origin.as_ref().unwrap();
    assert_eq!(origin.conversation.as_str(), "room-1");
    assert_eq!(origin.voice.as_deref(), Some("voice:1:2:7"));
    assert!(run.note.contains("{\"revision\":1}") && run.note.contains("{\"revision\":2}"));
    assert!(run.note.contains("announce my move"));
}

#[tokio::test]
async fn a_watch_ends_at_its_lifetime_and_after_failed_checks() {
    let s = setup();
    let short = s.watcher.create(&alex(), plan(10, 60)).await.unwrap();
    s.runner.tick(after(61)).await;
    let short = s.watcher.store.get(short.id).await.unwrap().unwrap();
    assert_eq!(short.state, WatchState::Expired);

    let watch = s.watcher.create(&alex(), plan(10, 3600)).await.unwrap();
    s.page.set(None);
    for check in 1..=5 {
        s.runner.tick(after(11 * check)).await;
    }
    let watch = s.watcher.store.get(watch.id).await.unwrap().unwrap();
    assert_eq!(watch.state, WatchState::Failed);
    let runs = s.turns.0.lock().unwrap().clone();
    assert_eq!(runs.len(), 1, "one note that it stopped");
    assert!(runs[0].note.contains("stopped"), "{}", runs[0].note);
}

#[tokio::test]
async fn a_source_that_cannot_be_read_is_refused_at_creation() {
    let s = setup();
    s.page.set(None);
    let refused = s.watcher.create(&alex(), plan(10, 60)).await;
    assert!(matches!(refused, Err(WatchError::Source(_))), "{refused:?}");
}
