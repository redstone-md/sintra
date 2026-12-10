//! A watch firing: its note becomes a proactive turn of the voice room it
//! was asked in, spoken there and kept in that room's history.

use super::host::setup;
use super::voice::spoken;
use async_trait::async_trait;
use jiff::{SignedDuration, Timestamp};
use sintra_agent::HistoryStore;
use sintra_identity::{Acl, Assurance, Principal, Role};
use sintra_scheduler::{
    Extract, MemoryWatches, Requester, Source, WatchPlan, WatchRunner, WatchSettings, WatchSource,
    Watcher,
};
use sintra_shared::{ChannelId, ConversationId, DomainError, Locale, Origin, PrincipalId};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The chess room's move list, changed by the test.
struct Board(Mutex<String>);

#[async_trait]
impl WatchSource for Board {
    async fn read(&self, _: &Source) -> Result<String, DomainError> {
        Ok(self.0.lock().unwrap().clone())
    }
}

#[tokio::test]
async fn a_change_is_answered_aloud_in_the_room_it_was_asked_in() {
    let s = setup(false);
    s.host.handle(spoken("Сыграем в шахматы, ты чёрные")).await;
    let board = Arc::new(Board(Mutex::new("[]".into())));
    let acl = Acl::from_toml(super::host::ACL).unwrap();
    let watcher = Arc::new(Watcher::new(
        Arc::new(MemoryWatches::default()),
        board.clone(),
        acl.directory,
        WatchSettings::default(),
    ));
    let alex = Requester {
        principal: Principal {
            id: PrincipalId::new("alex"),
            roles: vec![Role::new("owner")],
            locale: Locale::Ru,
        },
        assurance: Assurance::Account,
        audience: 2,
        origin: Some(Origin {
            channel: ChannelId::new("telegram"),
            conversation: ConversationId::new("room"),
            sender: "1".into(),
            voice: Some("voice:room".into()),
        }),
    };
    let plan = WatchPlan {
        label: "chess board".into(),
        source: Source::new("https://chess.example/state", [], Extract::Text).unwrap(),
        instruction: "answer with your move".into(),
        interval: None,
        lifetime: None,
    };
    watcher.create(&alex, plan).await.unwrap();
    *board.0.lock().unwrap() = "[e2e4]".into();
    let runner = WatchRunner::new(watcher, Arc::new(s.host.clone()));
    runner
        .tick(Timestamp::now() + SignedDuration::from_mins(1))
        .await;

    let mut saved = Vec::new();
    for _ in 0..200 {
        saved = s.history.history("telegram:room").await.unwrap();
        if saved.len() == 4 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(
        saved.len(),
        4,
        "the watch turn joined the room's conversation"
    );
    assert!(
        saved[2].content.starts_with("[watch #1]"),
        "{}",
        saved[2].content
    );
    assert!(saved[2].content.contains("[e2e4]"));
    let streams = s.channel.streams.lock().unwrap().clone();
    assert_eq!(streams.len(), 2, "spoken through the room's reply stream");
    assert!(streams[1].finished.lock().unwrap().is_some());
}
