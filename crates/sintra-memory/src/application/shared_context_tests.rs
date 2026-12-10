//! The digest of a person's other conversations.

use crate::{
    Exchange, Here, InMemoryRecent, Listener, RecentLog, RecentMessage, SharedContext, Speaker,
};
use sintra_config::{MemoryConfig, PersonaConfig};
use sintra_shared::PrincipalId;
use std::sync::Arc;

fn exchange<'a>(place: &'a str, request: &'a str, reply: &'a str) -> Exchange<'a> {
    Exchange {
        place,
        voice: place.starts_with("discord"),
        private: !place.starts_with("discord"),
        request,
        reply,
    }
}

#[tokio::test]
async fn a_turn_sees_the_persons_recent_messages_elsewhere() {
    let config = MemoryConfig {
        shared_context_messages: 2,
        shared_context_hours: 2,
        ..MemoryConfig::default()
    };
    let log = Arc::new(InMemoryRecent::new());
    let shared = SharedContext::new(log.clone(), Arc::new((config, PersonaConfig::default())));
    let (alex, sam) = (PrincipalId::new("alex"), PrincipalId::new("sam"));
    let old = RecentMessage {
        place: "telegram:1".into(),
        voice: false,
        private: true,
        speaker: Speaker::Person,
        text: "Old news from yesterday".into(),
        at: jiff::Timestamp::now().as_millisecond() - 5 * 3_600_000,
    };
    log.append(&alex, &[old], 0).await.unwrap();
    let turns = [
        (&alex, exchange("telegram:1", "Buy milk tonight", "Noted")),
        (
            &alex,
            exchange("telegram:1", "My password is hunter2", "I will not keep it"),
        ),
        (&alex, exchange("discord:9", "Said in this room", "Heard")),
        (&sam, exchange("telegram:2", "Sam's own chat", "Ok")),
    ];
    for (person, turn) in turns {
        shared.record(person, turn).await;
    }
    let room = Here::Conversation("discord:9".into());
    let listener = |owner, audience| Listener {
        person: &alex,
        owner,
        here: &room,
        audience,
    };
    let block = shared.block(&listener(false, 1)).await.unwrap();
    assert!(
        block.contains("[Telegram private chat, just now] You: Noted"),
        "{block}"
    );
    assert!(block.contains("You: I will not keep it"), "{block}");
    for absent in ["Buy milk", "hunter2", "this room", "Old news", "Sam"] {
        assert!(!block.contains(absent), "{absent} leaked: {block}");
    }
    assert!(
        block.find("Noted") < block.find("I will not keep it"),
        "oldest first"
    );

    assert_eq!(
        shared.block(&listener(false, 3)).await,
        None,
        "a member's DMs stay out of a group"
    );
    let group = shared.block(&listener(true, 3)).await.unwrap();
    assert!(group.contains("do not repeat them"), "{group}");
}
