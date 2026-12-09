use super::{BotIdentity, to_event};
use crate::domain::addressing::GroupAddressing;
use crate::domain::event::ConversationKind;
use serde_json::{Value, json};
use serenity::model::channel::Message;
use serenity::model::id::UserId;
use sintra_shared::ChannelId;

const BOT_ID: u64 = 4242;
const GUILD: Option<u64> = Some(900);

fn user(id: u64, bot: bool) -> Value {
    json!({ "id": id.to_string(), "username": "alex", "global_name": "Alex K", "avatar": null, "bot": bot })
}

fn raw(author: Value, text: &str, guild: Option<u64>) -> Value {
    let mut raw = json!({
        "id": "7", "channel_id": "555", "author": author, "content": text,
        "timestamp": "2026-12-09T10:00:00+00:00", "edited_timestamp": null,
        "tts": false, "mention_everyone": false, "mentions": [], "mention_roles": [],
        "attachments": [], "embeds": [], "pinned": false, "type": 0
    });
    if let Some(guild) = guild {
        raw["guild_id"] = json!(guild.to_string());
    }
    raw
}

fn message(author: Value, text: &str, guild: Option<u64>) -> Message {
    serde_json::from_value(raw(author, text, guild)).expect("a valid Discord message")
}

fn reply(author: Value, text: &str, to: Value) -> Message {
    let mut value = raw(author, text, GUILD);
    value["type"] = json!(19);
    value["referenced_message"] = raw(to, "earlier", GUILD);
    serde_json::from_value(value).expect("a valid Discord reply")
}

fn map(message: &Message) -> Option<(ConversationKind, String, String, String, String)> {
    to_event(
        &ChannelId::new("discord"),
        message,
        &BotIdentity::new(UserId::new(BOT_ID)),
        &GroupAddressing::new(&[]),
    )
    .map(|e| {
        let conversation = e.conversation.to_string();
        (e.kind, conversation, e.sender, e.sender_name, e.text)
    })
}

#[test]
fn direct_messages_are_always_answered() {
    assert_eq!(
        map(&message(user(111, false), "привет <@4242>", None)),
        Some((
            ConversationKind::Direct,
            "555".into(),
            "111".into(),
            "Alex K".into(),
            "привет".into()
        ))
    );
}

#[test]
fn guild_messages_need_a_mention_a_reply_or_the_name() {
    let text = |m: &Message| map(m).map(|e| (e.0, e.4));
    let group = ConversationKind::Group { members: None };
    let mentioned = message(user(1, false), "<@!4242> weather?", GUILD);
    assert_eq!(text(&mentioned), Some((group, "weather?".into())));
    let answer = reply(user(1, false), "and tomorrow?", user(BOT_ID, true));
    assert_eq!(text(&answer), Some((group, "and tomorrow?".into())));
    let named = message(user(1, false), "Sintra, weather?", GUILD);
    assert_eq!(text(&named), Some((group, "weather?".into())));
    assert_eq!(text(&message(user(1, false), "weather?", GUILD)), None);
    let other = message(user(1, false), "<@42420> hi", GUILD);
    assert_eq!(text(&other), None);
    let to_person = reply(user(1, false), "ok", user(2, false));
    assert_eq!(text(&to_person), None);
}

#[test]
fn bots_and_system_messages_are_ignored() {
    assert_eq!(map(&message(user(9, true), "hi", None)), None);
    assert_eq!(map(&message(user(BOT_ID, false), "hi", None)), None);
    let mut pinned = raw(user(1, false), "<@4242>", GUILD);
    pinned["type"] = json!(6);
    let pinned: Message = serde_json::from_value(pinned).expect("a valid Discord message");
    assert_eq!(map(&pinned), None);
}
