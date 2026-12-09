use super::{BotIdentity, to_event};
use crate::domain::addressing::GroupAddressing;
use crate::domain::event::ConversationKind;
use serde_json::{Value, json};
use sintra_shared::ChannelId;
use teloxide::types::{Message, UserId};

const BOT_ID: u64 = 4242;

fn user(id: u64, is_bot: bool) -> Value {
    json!({ "id": id, "is_bot": is_bot, "first_name": "Alex", "last_name": "K" })
}

fn message(chat: Value, from: Value, text: &str, reply_from: Option<Value>) -> Message {
    let mut raw = json!({
        "message_id": 7, "date": 1_700_000_000, "chat": chat, "from": from, "text": text
    });
    if let Some(author) = reply_from {
        raw["reply_to_message"] = json!({
            "message_id": 6, "date": 1_700_000_000, "chat": raw["chat"].clone(),
            "from": author, "text": "earlier"
        });
    }
    serde_json::from_value(raw).expect("a valid Telegram message")
}

fn private() -> Value {
    json!({ "id": 111, "type": "private", "first_name": "Alex" })
}

fn group() -> Value {
    json!({ "id": -100_500, "type": "supergroup", "title": "Home" })
}

fn map(message: &Message) -> Option<(ConversationKind, String, String, String)> {
    let me = BotIdentity {
        id: UserId(BOT_ID),
        mention: "@sintra_bot".into(),
    };
    to_event(
        &ChannelId::new("telegram"),
        message,
        &me,
        &GroupAddressing::new(&[]),
    )
    .map(|e| (e.kind, e.conversation.to_string(), e.sender, e.text))
}

#[test]
fn private_messages_are_always_answered() {
    let event = map(&message(private(), user(111, false), "привет", None)).unwrap();
    assert_eq!(
        event,
        (
            ConversationKind::Direct,
            "111".into(),
            "111".into(),
            "привет".into()
        )
    );
    let from = message(private(), user(111, false), "hi", None)
        .from
        .unwrap();
    assert_eq!(from.full_name(), "Alex K");
}

#[test]
fn groups_need_a_mention_a_reply_or_the_name() {
    let unknown_size = ConversationKind::Group { members: None };
    let mentioned = map(&message(
        group(),
        user(1, false),
        "@sintra_bot weather?",
        None,
    ));
    assert_eq!(
        mentioned,
        Some((
            unknown_size,
            "-100500".into(),
            "1".into(),
            "weather?".into()
        ))
    );
    let reply = message(
        group(),
        user(1, false),
        "and tomorrow?",
        Some(user(BOT_ID, true)),
    );
    assert_eq!(map(&reply).unwrap().3, "and tomorrow?");
    let named = message(group(), user(1, false), "Sintra, weather?", None);
    assert_eq!(map(&named).unwrap().3, "weather?");
    assert_eq!(
        map(&message(group(), user(1, false), "weather?", None)),
        None
    );
    let reply_to_person = message(group(), user(1, false), "ok", Some(user(2, false)));
    assert_eq!(map(&reply_to_person), None);
}

#[test]
fn bots_and_channels_are_ignored() {
    assert_eq!(map(&message(private(), user(9, true), "hi", None)), None);
    let channel = json!({ "id": -100_600, "type": "channel", "title": "News" });
    assert_eq!(
        map(&message(channel, user(1, false), "@sintra_bot hi", None)),
        None
    );
}
