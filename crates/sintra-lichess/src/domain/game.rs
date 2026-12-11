//! Games as the Bot API streams them, and the events of the account.

use crate::domain::challenge::{Challenge, Variant};
use crate::domain::player::Player;
use serde::Deserialize;

/// A game in the account's list and in `gameStart`/`gameFinish` events.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSummary {
    /// Game id, eight characters.
    pub game_id: String,
    /// Sintra's colour.
    #[serde(default)]
    pub color: String,
    /// The position now.
    #[serde(default)]
    pub fen: String,
    /// The last move in UCI.
    #[serde(default)]
    pub last_move: String,
    /// The opponent.
    #[serde(default)]
    pub opponent: Player,
    /// Whether Sintra is to move.
    #[serde(default)]
    pub is_my_turn: bool,
    /// Sintra's clock in seconds.
    #[serde(default)]
    pub seconds_left: Option<u64>,
    /// Rated or casual.
    #[serde(default)]
    pub rated: bool,
    /// `blitz`, `rapid` and so on.
    #[serde(default)]
    pub speed: String,
    /// Winner's colour of a finished game.
    #[serde(default)]
    pub winner: Option<String>,
}

/// The account's games now, `GET /api/account/playing`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Playing {
    /// Games in progress.
    #[serde(default)]
    pub now_playing: Vec<GameSummary>,
}

/// The clock of a game, in milliseconds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct Clock {
    /// Initial time.
    #[serde(default)]
    pub initial: u64,
    /// Increment.
    #[serde(default)]
    pub increment: u64,
}

/// The state of a game: moves, clocks, status and offers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct GameState {
    /// Moves so far in UCI, separated by spaces.
    #[serde(default)]
    pub moves: String,
    /// White's time left in milliseconds.
    #[serde(default)]
    pub wtime: u64,
    /// Black's time left in milliseconds.
    #[serde(default)]
    pub btime: u64,
    /// `started`, `mate`, `resign`, `draw` and so on.
    #[serde(default)]
    pub status: String,
    /// Winner's colour once it is over.
    #[serde(default)]
    pub winner: Option<String>,
    /// White offers a draw.
    #[serde(default)]
    pub wdraw: bool,
    /// Black offers a draw.
    #[serde(default)]
    pub bdraw: bool,
}

impl GameState {
    /// Whether the game still goes on.
    pub fn ongoing(&self) -> bool {
        matches!(self.status.as_str(), "created" | "started")
    }

    /// Number of half-moves played.
    pub fn plies(&self) -> usize {
        self.moves.split_whitespace().count()
    }
}

/// The first line of a game stream: everything about the game.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameFull {
    /// Game id.
    pub id: String,
    /// White.
    #[serde(default)]
    pub white: Player,
    /// Black.
    #[serde(default)]
    pub black: Player,
    /// `startpos` or a FEN.
    #[serde(default)]
    pub initial_fen: String,
    /// The variant.
    #[serde(default)]
    pub variant: Variant,
    /// Rated or casual.
    #[serde(default)]
    pub rated: bool,
    /// `blitz`, `rapid` and so on.
    #[serde(default)]
    pub speed: String,
    /// Absent for correspondence and unlimited games.
    #[serde(default)]
    pub clock: Option<Clock>,
    /// The state when the stream opened.
    #[serde(default)]
    pub state: GameState,
}

/// A chat message in a game.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct ChatLine {
    /// Who wrote it; `lichess` for the server's own lines.
    #[serde(default)]
    pub username: String,
    /// The message.
    #[serde(default)]
    pub text: String,
    /// `player` or `spectator`.
    #[serde(default)]
    pub room: String,
}

/// A line of a game stream.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum GameEvent {
    /// The whole game; always first.
    GameFull(Box<GameFull>),
    /// The state after a move, an offer or the end.
    GameState(GameState),
    /// A chat message.
    ChatLine(ChatLine),
    /// Anything else, such as `opponentGone`.
    #[serde(other)]
    Other,
}

/// A line of the account's event stream.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AccountEvent {
    /// A game started.
    GameStart {
        /// The game.
        game: GameSummary,
    },
    /// A game ended.
    GameFinish {
        /// The game.
        game: GameSummary,
    },
    /// A challenge arrived or was sent.
    Challenge {
        /// The challenge.
        challenge: Challenge,
    },
    /// Anything else: cancelled or declined challenges.
    #[serde(other)]
    Other,
}
