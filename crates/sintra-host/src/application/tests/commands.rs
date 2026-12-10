//! Commands answered before the agent, through the channel host.

use super::host::setup;
use super::message;
use sintra_agent::HistoryStore;
use sintra_channels::InboundSink;
use std::time::Duration;

#[tokio::test]
async fn help_clear_and_context_are_answered_without_the_agent() {
    let s = setup(false);
    s.host.handle(message("1", "100", "hello")).await;
    s.host.handle(message("1", "100", "/context")).await;
    s.host.handle(message("1", "100", "/clear")).await;
    s.host.handle(message("3", "100", "/help@sintra_bot")).await;

    let texts = s.channel.texts();
    assert_eq!(texts[0], "seen 2");
    assert!(texts[1].contains("messages: 2"), "{texts:?}");
    assert!(texts[1].contains("model: scripted"), "{texts:?}");
    assert!(texts[2].starts_with("Done"), "{texts:?}");
    assert!(
        texts[3].starts_with("Команды:"),
        "a Russian person: {texts:?}"
    );
    assert!(s.history.history("telegram:100").await.unwrap().is_empty());
}

#[tokio::test]
async fn unknown_commands_and_btw_reach_the_agent_but_btw_is_not_saved() {
    let s = setup(false);
    s.host.handle(message("1", "100", "/weather Paris")).await;
    s.host
        .handle(message("1", "100", "/btw what is 2+2?"))
        .await;
    s.host.handle(message("1", "100", "/btw")).await;

    let texts = s.channel.texts();
    assert_eq!(texts[..2], ["seen 2", "seen 4"], "/btw sees the history");
    assert!(texts[2].starts_with("Put the question"), "{texts:?}");
    assert_eq!(s.history.history("telegram:100").await.unwrap().len(), 2);
}

#[tokio::test]
async fn model_switches_for_the_owner_only_and_per_conversation() {
    let s = setup(false);
    s.host.handle(message("3", "100", "/model groq")).await;
    s.host.handle(message("1", "100", "/model mistral")).await;
    s.host.handle(message("1", "100", "/model GROQ")).await;
    s.host.handle(message("1", "100", "hi")).await;
    s.host.handle(message("1", "200", "hi")).await;

    let texts = s.channel.texts();
    assert_eq!(texts[0], "Вам нельзя менять модель.");
    assert!(texts[1].contains("Configured: scripted, groq"), "{texts:?}");
    assert!(texts[2].contains("tries groq first"), "{texts:?}");
    assert_eq!(texts[3..], ["from groq", "seen 2"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn stop_cancels_the_running_turn_and_drops_the_queue() {
    let s = setup(false);
    s.host.push(message("1", "100", "wait for it")).await;
    s.host.push(message("1", "100", "and this")).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    s.host.push(message("1", "100", "/status")).await;
    assert!(s.channel.wait_for(1).await[0].contains("in progress here"));
    s.host.push(message("1", "100", "/stop")).await;
    assert_eq!(s.channel.wait_for(2).await[1], "Stopped.");

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(s.channel.texts().len(), 2, "neither turn answered");
    assert!(s.history.history("telegram:100").await.unwrap().is_empty());
    s.host.push(message("1", "100", "/stop")).await;
    assert_eq!(
        s.channel.wait_for(3).await[2],
        "Nothing is running right now."
    );
}
