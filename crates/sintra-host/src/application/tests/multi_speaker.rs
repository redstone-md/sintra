//! Several people in one voice room: who said what reaches the model, and
//! nothing said while Sintra is busy or cut off is lost.

use super::room::{ALEX, MAX_A, MAX_B, Sim, asked};
use std::time::{Duration, Instant};

/// Two people share the nickname "Max"; Alex is named in `acl.toml`.
#[tokio::test(flavor = "multi_thread")]
async fn phrases_said_during_a_turn_reach_the_next_one_with_their_speakers() {
    let sim = Sim::new(true);
    sim.say(ALEX, "what's the weather?").await;
    sim.requests(1).await;
    sim.say(MAX_A, "tell me a joke").await;
    sim.say(MAX_B, "what time is it?").await;
    sim.say(ALEX, "in Moscow").await;
    sim.release(2);
    let requests = sim.requests(2).await;

    let (first, system) = asked(&requests[0]);
    assert_eq!(first, "[Лёша] what's the weather?");
    assert!(
        system.contains(
            "People in the voice room now: Лёша, Max #2002, Max #3003. Speaking now: Лёша."
        ),
        "{system}"
    );
    let (second, system) = asked(&requests[1]);
    assert_eq!(
        second,
        "[Max #2002] tell me a joke\n[Max #3003] what time is it?\n[Лёша] in Moscow"
    );
    assert!(system.contains("Speaking now: Лёша."), "{system}");
    // In order: the second turn sees the first one answered.
    assert!(
        requests[1]
            .iter()
            .any(|m| m.content == "[Лёша] what's the weather?")
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(sim.requests(2).await.len(), 2, "one turn for the batch");
    assert!(sim.room.sent.lock().unwrap().is_empty(), "no busy notice");
}

/// More phrases than a lane may queue are all kept, in order.
#[tokio::test(flavor = "multi_thread")]
async fn a_crowd_talking_over_a_turn_loses_nothing() {
    let sim = Sim::new(true);
    sim.say(ALEX, "start").await;
    sim.requests(1).await;
    let people = [MAX_A, MAX_B, ALEX];
    for n in 0..9 {
        sim.say(people[n % 3], &format!("phrase {n}")).await;
    }
    sim.release(2);
    let requests = sim.requests(2).await;
    let (batch, _) = asked(&requests[1]);
    let phrases: Vec<&str> = batch
        .lines()
        .map(|line| line.split("] ").nth(1).unwrap())
        .collect();
    let expected: Vec<String> = (0..9).map(|n| format!("phrase {n}")).collect();
    assert_eq!(phrases, expected);
    assert!(batch.starts_with("[Max #2002] phrase 0\n[Max #3003] phrase 1\n[Лёша] phrase 2"));
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(sim.requests(2).await.len(), 2);
    assert!(sim.room.sent.lock().unwrap().is_empty());
}

/// Max cuts off the reply to Alex: the history keeps Alex's question, the
/// part that was heard, and Max's words, in that order.
#[tokio::test(flavor = "multi_thread")]
async fn an_interruption_keeps_the_heard_reply_and_the_interrupter() {
    let sim = Sim::new(true);
    sim.say(ALEX, "tell a long story").await;
    sim.stream(0).await.interrupt(MAX_A, "Once upon a time");
    sim.say(MAX_A, "what is two plus two?").await;
    sim.release(1);
    let requests = sim.requests(2).await;
    let (second, _) = asked(&requests[1]);
    assert_eq!(second, "[Max #2002] what is two plus two?");
    let seen: Vec<&str> = requests[1].iter().map(|m| m.content.as_str()).collect();
    let story = seen.iter().position(|m| *m == "[Лёша] tell a long story");
    let heard = seen
        .iter()
        .position(|m| *m == "Once upon a time [interrupted]");
    assert!(story.is_some() && heard == story.map(|i| i + 1), "{seen:?}");
    sim.stream(1).await;
    sim.wait_history(4).await;
}

/// Cut off by someone else before a word was spoken, the question stays
/// in the history as unanswered for the next turn.
#[tokio::test(flavor = "multi_thread")]
async fn a_question_cut_off_by_someone_else_stays_unanswered_in_the_history() {
    let sim = Sim::new(true);
    sim.say(ALEX, "what's the weather?").await;
    sim.stream(0).await.interrupt(MAX_B, "");
    let history = sim.wait_history(2).await;
    assert_eq!(
        history,
        [
            "User: [Лёша] what's the weather?",
            "Assistant: [interrupted]"
        ]
    );
}

/// The asker cuts off their own batched turn before it is spoken: the room
/// carries their words, and the others' phrases in the batch stay.
#[tokio::test(flavor = "multi_thread")]
async fn an_asker_cutting_off_a_batch_keeps_the_others_phrases() {
    let sim = Sim::new(true);
    sim.say(ALEX, "first").await;
    sim.requests(1).await;
    sim.say(MAX_A, "play jazz later").await;
    sim.say(ALEX, "what's the").await;
    sim.release(1);
    sim.requests(2).await;
    let batch = sim.stream(1).await;
    assert_eq!(batch.user, ALEX);
    batch.interrupt(ALEX, "");
    let history = sim.wait_history(4).await;
    assert_eq!(
        history[2..],
        [
            "User: [Max #2002] play jazz later",
            "Assistant: [interrupted]"
        ]
    );
}

/// One person alone is answered at once: no batching window.
#[tokio::test(flavor = "multi_thread")]
async fn a_single_speaker_is_answered_without_waiting() {
    let sim = Sim::new(false);
    let start = Instant::now();
    sim.say(MAX_B, "hi").await;
    let requests = sim.requests(1).await;
    assert!(start.elapsed() < Duration::from_millis(500));
    assert_eq!(asked(&requests[0]).0, "[Max #3003] hi");
    assert_eq!(
        sim.stream(0).await.finished.lock().unwrap().as_deref(),
        Some("reply 1")
    );
}
