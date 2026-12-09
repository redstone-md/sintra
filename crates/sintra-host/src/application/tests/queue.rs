//! Pushed events: arrival order, the per-conversation queue and rate limits.

use super::host::{ACL, setup, setup_with};
use super::message;
use crate::application::lanes::MAX_WAITING;
use sintra_agent::{HistoryStore, SessionStore};
use sintra_channels::InboundSink;
use sintra_llm::Role;
use std::sync::Arc;
use std::time::Duration;

#[tokio::test(flavor = "multi_thread")]
async fn pushed_turns_run_one_at_a_time_in_arrival_order() {
    let s = setup(false);
    for text in ["one", "two", "three"] {
        s.host.push(message("1", "100", text)).await;
    }
    // Run in parallel, every turn would see only the system prompt and its message.
    assert_eq!(s.channel.wait_for(3).await, ["seen 2", "seen 4", "seen 6"]);
    let asked: Vec<String> = s
        .history
        .history("telegram:100")
        .await
        .unwrap()
        .into_iter()
        .filter(|m| m.role == Role::User)
        .map(|m| m.content)
        .collect();
    assert_eq!(asked, ["one", "two", "three"]);
}

#[tokio::test]
async fn a_flooded_conversation_runs_only_the_queue_and_says_busy_once() {
    let s = setup(false);
    for n in 0..10 {
        s.host.push(message("1", "100", &format!("m{n}"))).await;
    }
    s.channel.wait_for(MAX_WAITING + 2).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let texts = s.channel.texts();
    let turns = texts.iter().filter(|t| t.starts_with("seen")).count();
    assert_eq!(turns, 1 + MAX_WAITING, "{texts:?}");
    assert_eq!(texts.len(), turns + 1, "one busy notice: {texts:?}");
}

#[tokio::test]
async fn guests_are_rate_limited() {
    let acl = format!("{ACL}[guests]\nroles = [\"guest\"]\n");
    let history: Arc<dyn HistoryStore> = Arc::new(SessionStore::new(8, 40));
    let (host, channel) = setup_with(&acl, false, history);
    for chat in 0..5 {
        host.push(message("7", &chat.to_string(), "hi")).await;
    }
    channel.wait_for(3).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(channel.texts().len(), 3, "a guest's burst is three turns");
}

#[tokio::test(flavor = "multi_thread")]
async fn stalled_deliveries_hold_no_turn_slots() {
    let s = setup(false);
    // More stalled conversations than there are turn slots.
    for chat in 0..6 {
        s.host
            .push(message("1", &format!("hang{chat}"), "hi"))
            .await;
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    s.host.push(message("1", "100", "hi")).await;
    assert_eq!(s.channel.wait_for(1).await, ["seen 2"]);
}
