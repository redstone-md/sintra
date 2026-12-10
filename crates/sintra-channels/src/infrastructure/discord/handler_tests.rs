use super::super::mapping::BotIdentity;
use super::Handler;
use crate::domain::addressing::GroupAddressing;
use crate::domain::channel::InboundSink;
use crate::domain::event::InboundEvent;
use serde_json::json;
use serenity::all::{Http, Message, UserId};
use sintra_shared::ChannelId;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Counting(AtomicUsize);

#[async_trait::async_trait]
impl InboundSink for Counting {
    async fn push(&self, _event: InboundEvent) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn direct_message() -> Message {
    serde_json::from_value(json!({
        "id": "7", "channel_id": "555", "content": "hi",
        "author": { "id": "1", "username": "alex", "avatar": null, "bot": false },
        "timestamp": "2026-12-09T10:00:00+00:00", "edited_timestamp": null,
        "tts": false, "mention_everyone": false, "mentions": [], "mention_roles": [],
        "attachments": [], "embeds": [], "pinned": false, "type": 0
    }))
    .expect("a valid Discord message")
}

#[tokio::test]
async fn a_closed_connection_forwards_nothing() {
    let sink = Arc::new(Counting::default());
    let handler = Handler {
        channel: ChannelId::new("discord"),
        http: Arc::new(Http::new("token")),
        me: BotIdentity::new(UserId::new(4242)),
        addressing: GroupAddressing::new(&[]),
        sink: sink.clone(),
        counts: Default::default(),
        ready: Mutex::new(None),
        stopping: Arc::new(AtomicBool::new(false)),
        pending: Default::default(),
        registered: AtomicBool::new(false),
        voice: None,
    };
    handler.forward(&direct_message()).await;
    assert_eq!(sink.0.load(Ordering::SeqCst), 1);
    // A shard serenity starts after the close must not answer a second time.
    handler.stopping.store(true, Ordering::SeqCst);
    handler.forward(&direct_message()).await;
    assert_eq!(sink.0.load(Ordering::SeqCst), 1);
}
