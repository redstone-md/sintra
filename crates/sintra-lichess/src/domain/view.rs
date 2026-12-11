//! A game as Sintra sees it: its colour, the opponent, the moves and the
//! position, written for the model.

use crate::domain::error::LichessError;
use crate::domain::game::{GameFull, GameState};
use crate::domain::player::{Player, clock};
use crate::domain::position::Replay;
use std::fmt::Write;

/// A game from the account's side.
#[derive(Debug, Clone)]
pub struct GameView {
    /// The whole game as streamed first.
    pub full: GameFull,
    /// The state now.
    pub state: GameState,
    /// Sintra's colour: `white` or `black`.
    pub color: &'static str,
    /// The moves replayed.
    pub replay: Replay,
}

impl GameView {
    /// The game seen by the account `me`.
    pub fn new(full: GameFull, state: GameState, me: &str) -> Result<Self, LichessError> {
        if !matches!(full.variant.key.as_str(), "" | "standard" | "fromPosition") {
            return Err(LichessError::Invalid(format!(
                "game {} is {}; Sintra plays standard chess only",
                full.id, full.variant.key
            )));
        }
        let color = if full.black.is(me) { "black" } else { "white" };
        let replay = Replay::new(&full.initial_fen, &state.moves)?;
        Ok(Self {
            full,
            state,
            color,
            replay,
        })
    }

    /// The game id.
    pub fn id(&self) -> &str {
        &self.full.id
    }

    /// The opponent.
    pub fn opponent(&self) -> &Player {
        if self.color == "white" {
            &self.full.black
        } else {
            &self.full.white
        }
    }

    /// Whether Sintra is to move in a game that goes on.
    pub fn my_turn(&self) -> bool {
        self.state.ongoing() && self.replay.turn() == self.color
    }

    /// Whether the opponent offers a draw now.
    pub fn draw_offered(&self) -> bool {
        if self.color == "white" {
            self.state.bdraw
        } else {
            self.state.wdraw
        }
    }

    /// The report of `lichess.state`.
    pub fn render(&self) -> String {
        let mut out = format!(
            "Game {id} · you play {color} vs {opponent} · {rated} {speed}",
            id = self.id(),
            color = self.color,
            opponent = self.opponent().shown(),
            rated = if self.full.rated { "rated" } else { "casual" },
            speed = self.full.speed,
        );
        if let Some(c) = self.full.clock {
            let shown = clock(
                u32::try_from(c.initial / 1000).ok(),
                u32::try_from(c.increment / 1000).ok(),
            );
            let _ = write!(out, " {}", shown.unwrap_or_default());
        }
        let _ = write!(out, " · status {}", self.state.status);
        if let Some(winner) = &self.state.winner {
            let _ = write!(out, ", {winner} won");
        }
        let moves = self.replay.numbered();
        let _ = write!(
            out,
            "\nMoves: {}\nFEN: {}\n",
            if moves.is_empty() {
                "(none yet)"
            } else {
                &moves
            },
            self.replay.fen()
        );
        if self.full.clock.is_some() {
            let _ = writeln!(
                out,
                "Clocks: white {}, black {}",
                minutes(self.state.wtime),
                minutes(self.state.btime)
            );
        }
        if !self.state.ongoing() {
            out.push_str("The game is over.");
            return out;
        }
        if self.draw_offered() {
            out.push_str("The opponent offers a draw (lichess.draw accept=true or false).\n");
        }
        if self.my_turn() {
            let _ = write!(
                out,
                "Your move as {}. Legal moves: {}",
                self.color,
                self.replay.legal().join(" ")
            );
        } else {
            let _ = write!(
                out,
                "{} to move: wait for the opponent.",
                self.replay.turn()
            );
        }
        out
    }
}

/// Milliseconds as `m:ss`.
fn minutes(ms: u64) -> String {
    let seconds = ms / 1000;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
