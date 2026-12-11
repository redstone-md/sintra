//! The event runner against a local stand-in for lichess.org: a known
//! player's challenge is accepted and announced, and the started game gives
//! Sintra a turn because it moves first.

mod mock;

use async_trait::async_trait;
use mock::{BOT, Mock, game_full, lichess};
use sintra_lichess::{GameTurn, GameTurns, LichessRunner};
use sintra_shared::DomainError;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Default)]
struct Turns(Mutex<Vec<GameTurn>>);

#[async_trait]
impl GameTurns for Turns {
    async fn start(&self, turn: GameTurn) -> Result<(), DomainError> {
        self.0.lock().unwrap().push(turn);
        Ok(())
    }
}

const CHALLENGE: &str = r#"{"type":"challenge","challenge":{"id":"cMB4MrbB","status":"created","challenger":{"id":"alexchess","name":"AlexChess","rating":1620},"destUser":{"id":"sintrabot","name":"SintraBot","title":"BOT"},"variant":{"key":"standard"},"rated":false,"speed":"blitz","timeControl":{"type":"clock","limit":300,"increment":2},"color":"random"}}"#;
const STRANGER: &str = r#"{"type":"challenge","challenge":{"id":"zzzz9999","challenger":{"id":"stranger","name":"Stranger"},"variant":{"key":"standard"},"speed":"blitz","timeControl":{"type":"unlimited"}}}"#;
const START: &str = r#"{"type":"gameStart","game":{"fullId":"cMB4MrbBxxxx","gameId":"cMB4MrbB","color":"white","isMyTurn":true,"opponent":{"id":"alexchess","username":"AlexChess"}}}"#;

#[tokio::test(flavor = "multi_thread")]
async fn a_known_challenge_is_accepted_and_the_first_move_starts_a_turn() {
    let mock = Mock::default();
    mock.answer("GET /api/account", 200, BOT);
    mock.answer(
        "GET /api/stream/event",
        200,
        &format!("{STRANGER}\n\n{CHALLENGE}\n{START}\n"),
    );
    mock.answer("POST /api/challenge/cMB4MrbB/accept", 200, r#"{"ok":true}"#);
    mock.answer(
        "GET /api/bot/game/stream/cMB4MrbB",
        200,
        &game_full("cMB4MrbB", true, ""),
    );
    let dir = tempfile::tempdir().unwrap();
    let lichess = lichess(&mock.serve().await, &[("AlexChess", "alex")], &dir);
    let turns = Arc::new(Turns::default());
    let runner = LichessRunner::new(lichess, turns.clone());

    let seen = turns.clone();
    let enough = async move {
        for _ in 0..100 {
            if seen.0.lock().unwrap().len() >= 2 {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    runner.run(enough).await;

    let notes: Vec<String> = turns
        .0
        .lock()
        .unwrap()
        .iter()
        .map(|t| t.note.clone())
        .collect();
    assert_eq!(notes.len(), 2, "{notes:#?}");
    assert!(
        notes[0].contains("You accepted <lichess>challenge cMB4MrbB from AlexChess (1620)"),
        "{}",
        notes[0]
    );
    assert!(notes[0].contains("the person alex"), "{}", notes[0]);
    assert!(notes[1].contains("[lichess game cMB4MrbB]"), "{}", notes[1]);
    assert!(
        notes[1].contains("It is your move as white"),
        "{}",
        notes[1]
    );
    assert!(notes[1].contains("lichess.move"), "{}", notes[1]);
    let seen = mock.seen();
    assert!(
        seen.contains(&"POST /api/challenge/cMB4MrbB/accept".to_owned()),
        "{seen:?}"
    );
    assert!(
        !seen.iter().any(|r| r.contains("zzzz9999")),
        "strangers are left alone: {seen:?}"
    );
}
