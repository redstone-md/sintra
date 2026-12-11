//! The Lichess tools: names, descriptions, risk and argument schemas.

use crate::domain::tool::Risk;
use serde_json::{Value, json};
use sintra_lichess::DECLINE_REASONS;

/// Which tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Accept,
    Decline,
    Challenge,
    Games,
    State,
    Move,
    Resign,
    Draw,
    Chat,
    Upgrade,
}

/// Every Lichess tool.
pub(super) const ALL: [Kind; 10] = [
    Kind::Accept,
    Kind::Decline,
    Kind::Challenge,
    Kind::Games,
    Kind::State,
    Kind::Move,
    Kind::Resign,
    Kind::Draw,
    Kind::Chat,
    Kind::Upgrade,
];

impl Kind {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Accept => "lichess.accept",
            Self::Decline => "lichess.decline",
            Self::Challenge => "lichess.challenge",
            Self::Games => "lichess.games",
            Self::State => "lichess.state",
            Self::Move => "lichess.move",
            Self::Resign => "lichess.resign",
            Self::Draw => "lichess.draw",
            Self::Chat => "lichess.chat",
            Self::Upgrade => "lichess.upgrade",
        }
    }

    pub(super) fn risk(self) -> Risk {
        match self {
            Self::Games | Self::State => Risk::Read,
            Self::Chat => Risk::Exfil,
            Self::Upgrade => Risk::Sensitive,
            _ => Risk::Act,
        }
    }

    pub(super) fn description(self) -> &'static str {
        match self {
            Self::Accept => {
                "Accept a Lichess challenge by id. Sintra plays chess on Lichess only through the official Bot API with its BOT account, never through the browser. When it is your move you get a turn on your own; you never need to be told 'I moved'."
            }
            Self::Decline => "Decline a Lichess challenge by id, optionally with a reason.",
            Self::Challenge => {
                "Challenge a Lichess user to a standard game from Sintra's BOT account: rated or casual, a clock of minutes plus increment seconds, or days per move. The game starts when they accept."
            }
            Self::Games => "List Sintra's Lichess games in progress with whose move it is.",
            Self::State => {
                "Read a Lichess game: colours, opponent, moves in SAN, FEN, clocks, draw offers, whose turn it is and, on your turn, the legal moves."
            }
            Self::Move => {
                "Play your move in a Lichess game, in SAN (Nf3, O-O, exd5, e8=Q) or UCI (g1f3). The move is checked against the position first; optionally offer a draw with it. Afterwards say briefly what the opponent played and your reply."
            }
            Self::Resign => {
                "Resign a Lichess game. Only when the people you play for agree or the position is hopeless."
            }
            Self::Draw => {
                "Offer or accept a draw in a Lichess game (accept=true), or decline the opponent's offer (accept=false)."
            }
            Self::Chat => {
                "Write a short message (up to 140 characters) in a Lichess game's player chat, or the spectator chat."
            }
            Self::Upgrade => {
                "Owner only. Upgrade the Lichess account of LICHESS_TOKEN to a BOT account so Sintra may play by itself. Irreversible, and only possible for an account that has never played a game. Call it only after the owner explicitly confirmed, with confirm=true."
            }
        }
    }

    pub(super) fn parameters(self) -> Value {
        let object = |properties: Value, required: &[&str]| json!({"type": "object", "properties": properties, "required": required, "additionalProperties": false});
        let game = json!({"type": "string", "description": "Game id, e.g. PKDb4v2U"});
        let challenge = json!({"type": "string", "description": "Challenge id"});
        match self {
            Self::Accept => object(json!({"challenge": challenge}), &["challenge"]),
            Self::Decline => object(
                json!({"challenge": challenge, "reason": {"type": "string", "enum": DECLINE_REASONS}}),
                &["challenge"],
            ),
            Self::Challenge => object(
                json!({
                    "username": {"type": "string", "description": "Lichess username"},
                    "rated": {"type": "boolean", "description": "Rated game; default casual"},
                    "minutes": {"type": "number", "minimum": 0, "maximum": 180, "description": "Initial clock: 0.25, 0.5, 0.75, 1, 1.5 or whole minutes"},
                    "increment": {"type": "integer", "minimum": 0, "maximum": 60, "description": "Seconds added per move"},
                    "days": {"type": "integer", "enum": [1, 2, 3, 5, 7, 10, 14], "description": "Days per move, instead of a clock"},
                    "color": {"type": "string", "enum": ["random", "white", "black"]},
                }),
                &["username"],
            ),
            Self::Games => object(json!({}), &[]),
            Self::State | Self::Resign => object(json!({"game": game}), &["game"]),
            Self::Move => object(
                json!({
                    "game": game,
                    "move": {"type": "string", "description": "SAN or UCI"},
                    "offer_draw": {"type": "boolean"},
                }),
                &["game", "move"],
            ),
            Self::Draw => object(
                json!({"game": game, "accept": {"type": "boolean"}}),
                &["game", "accept"],
            ),
            Self::Chat => object(
                json!({
                    "game": game,
                    "text": {"type": "string", "maxLength": 140},
                    "spectators": {"type": "boolean", "description": "Write in the spectator chat instead"},
                }),
                &["game", "text"],
            ),
            Self::Upgrade => object(
                json!({"confirm": {"type": "boolean", "description": "true only after the owner confirmed the irreversible upgrade"}}),
                &["confirm"],
            ),
        }
    }
}
