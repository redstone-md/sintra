//! The tools' use cases against a local stand-in for lichess.org.

mod mock;

use mock::{BOT, Mock, game_full, lichess};
use sintra_lichess::LichessError;

#[tokio::test]
async fn a_normal_account_is_refused_with_the_upgrade_explained() {
    let mock = Mock::default();
    mock.answer(
        "GET /api/account",
        200,
        r#"{"id":"sintrared","username":"sintrared"}"#,
    );
    let dir = tempfile::tempdir().unwrap();
    let lichess = lichess(&mock.serve().await, &[], &dir);

    let error = lichess.accept("cMB4MrbB").await.unwrap_err();
    assert!(matches!(error, LichessError::NotBot { .. }), "{error:?}");
    let text = error.to_string();
    assert!(text.contains("POST /api/bot/account/upgrade"), "{text}");
    assert!(text.contains("irreversible"), "{text}");
    assert!(text.contains("never played"), "{text}");
    assert!(
        !mock.seen().iter().any(|r| r.contains("/accept")),
        "nothing is sent for a normal account: {:?}",
        mock.seen()
    );
}

#[tokio::test]
async fn a_move_in_san_is_checked_and_sent_as_uci() {
    let mock = Mock::default();
    mock.answer("GET /api/account", 200, BOT);
    mock.answer(
        "GET /api/bot/game/stream/PKDb4v2U",
        200,
        &game_full("PKDb4v2U", false, "e2e4 e7e5 g1f3"),
    );
    mock.answer(
        "POST /api/bot/game/PKDb4v2U/move/b8c6",
        200,
        r#"{"ok":true}"#,
    );
    let dir = tempfile::tempdir().unwrap();
    let lichess = lichess(&mock.serve().await, &[], &dir);

    let state = lichess.state("PKDb4v2U").await.unwrap();
    assert!(
        state.contains("you play black vs AlexChess (1620)"),
        "{state}"
    );
    assert!(state.contains("Moves: 1. e4 e5 2. Nf3"), "{state}");
    assert!(
        state.contains("Your move as black. Legal moves: "),
        "{state}"
    );

    let illegal = lichess.play("PKDb4v2U", "O-O", false).await.unwrap_err();
    assert!(
        matches!(illegal, LichessError::IllegalMove(_)),
        "{illegal:?}"
    );
    let played = lichess.play("PKDb4v2U", "Nc6", false).await.unwrap();
    assert_eq!(played, "Played Nc6 (b8c6) in game PKDb4v2U.");
    assert!(
        mock.seen()
            .contains(&"POST /api/bot/game/PKDb4v2U/move/b8c6".to_owned()),
        "{:?}",
        mock.seen()
    );
}
