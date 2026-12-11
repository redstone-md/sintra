//! Chess rules through shakmaty: the position after the game's moves, moves
//! in SAN for people, and the model's move, in SAN or UCI, checked and turned
//! into the UCI the Bot API takes.

use crate::domain::error::LichessError;
use shakmaty::fen::Fen;
use shakmaty::san::{San, SanPlus};
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, Color, EnPassantMode, Position};

/// A game replayed from its first position.
#[derive(Debug, Clone)]
pub struct Replay {
    position: Chess,
    san: Vec<String>,
    first_white: bool,
    first_number: u32,
}

impl Replay {
    /// Replays `moves` (UCI, space separated) from `initial_fen`, which is
    /// `startpos`, empty or a FEN.
    pub fn new(initial_fen: &str, moves: &str) -> Result<Self, LichessError> {
        let mut position = match initial_fen.trim() {
            "" | "startpos" => Chess::default(),
            fen => fen
                .parse::<Fen>()
                .map_err(|e| LichessError::Invalid(format!("unreadable FEN: {e}")))?
                .into_position(CastlingMode::Standard)
                .map_err(|e| LichessError::Invalid(format!("unplayable FEN: {e}")))?,
        };
        let first_white = position.turn() == Color::White;
        let first_number = position.fullmoves().get();
        let mut san = Vec::new();
        for uci in moves.split_whitespace() {
            let m = uci
                .parse::<UciMove>()
                .ok()
                .and_then(|m| m.to_move(&position).ok())
                .ok_or_else(|| LichessError::Invalid(format!("unreadable game move {uci}")))?;
            san.push(SanPlus::from_move_and_play_unchecked(&mut position, m).to_string());
        }
        Ok(Self {
            position,
            san,
            first_white,
            first_number,
        })
    }

    /// The colour to move: `white` or `black`.
    pub fn turn(&self) -> &'static str {
        match self.position.turn() {
            Color::White => "white",
            Color::Black => "black",
        }
    }

    /// The position as FEN.
    pub fn fen(&self) -> String {
        Fen::from_position(&self.position, EnPassantMode::Legal).to_string()
    }

    /// The last move in SAN.
    pub fn last_san(&self) -> Option<&str> {
        self.san.last().map(String::as_str)
    }

    /// The moves numbered as people write them: `1. e4 e5 2. Nf3`.
    pub fn numbered(&self) -> String {
        let mut out = Vec::new();
        let mut number = self.first_number;
        let mut white = self.first_white;
        for (i, san) in self.san.iter().enumerate() {
            if white {
                out.push(format!("{number}. {san}"));
            } else if i == 0 {
                out.push(format!("{number}... {san}"));
            } else {
                out.push(san.clone());
            }
            if !white {
                number += 1;
            }
            white = !white;
        }
        out.join(" ")
    }

    /// Every legal move in SAN.
    pub fn legal(&self) -> Vec<String> {
        self.position
            .legal_moves()
            .iter()
            .map(|m| San::from_move(&self.position, *m).to_string())
            .collect()
    }

    /// The model's move, given in SAN (`Nf3`, `O-O`, `exd5`, `e8=Q`) or UCI
    /// (`g1f3`, `e7e8q`), as UCI and SAN; an illegal move is refused with
    /// the legal ones.
    pub fn parse(&self, input: &str) -> Result<(String, String), LichessError> {
        let input = input.trim();
        let from_uci = input
            .to_ascii_lowercase()
            .parse::<UciMove>()
            .ok()
            .and_then(|uci| uci.to_move(&self.position).ok());
        let m = match from_uci {
            Some(m) => m,
            None => input
                .trim_end_matches(['+', '#', '!', '?'])
                .replace('0', "O")
                .parse::<San>()
                .ok()
                .and_then(|san| san.to_move(&self.position).ok())
                .ok_or_else(|| {
                    LichessError::IllegalMove(format!(
                        "{input} is not a legal move here; legal moves: {}",
                        self.legal().join(" ")
                    ))
                })?,
        };
        let san = SanPlus::from_move(self.position.clone(), m).to_string();
        Ok((m.to_uci(CastlingMode::Standard).to_string(), san))
    }
}

#[cfg(test)]
mod tests {
    use super::Replay;

    #[test]
    fn moves_in_san_or_uci_become_uci_and_illegal_ones_are_refused() {
        let game = Replay::new("startpos", "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6").unwrap();
        assert_eq!(game.turn(), "white");
        assert_eq!(game.numbered(), "1. e4 e5 2. Nf3 Nc6 3. Bc4 Nf6");
        assert_eq!(game.parse("O-O").unwrap(), ("e1g1".into(), "O-O".into()));
        assert_eq!(game.parse("0-0").unwrap().0, "e1g1");
        assert_eq!(game.parse("f3g5").unwrap(), ("f3g5".into(), "Ng5".into()));
        let refused = game.parse("Qxf7").unwrap_err().to_string();
        assert!(refused.contains("legal moves: "), "{refused}");
        let castled = Replay::new("startpos", "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6 e1g1").unwrap();
        assert_eq!(castled.last_san(), Some("O-O"));
    }
}
