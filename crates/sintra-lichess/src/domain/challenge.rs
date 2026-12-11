//! Challenges: the ones that arrive and the ones Sintra sends.

use crate::domain::error::LichessError;
use crate::domain::player::{Player, clock};
use serde::Deserialize;

/// Initial clock times Lichess accepts below a minute, in seconds.
const SHORT_LIMITS: [u32; 6] = [0, 15, 30, 45, 60, 90];
/// Longest initial clock time, in seconds.
const MAX_LIMIT: u32 = 10_800;
/// Longest increment, in seconds.
const MAX_INCREMENT: u32 = 60;
/// Days per move Lichess accepts for correspondence.
const DAYS: [u32; 7] = [1, 2, 3, 5, 7, 10, 14];

/// The time control of a challenge.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeControl {
    /// `clock`, `correspondence` or `unlimited`.
    #[serde(rename = "type", default)]
    pub kind: String,
    /// Initial time in seconds.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Increment in seconds.
    #[serde(default)]
    pub increment: Option<u32>,
    /// Days per move.
    #[serde(default)]
    pub days_per_turn: Option<u32>,
}

/// A variant: `standard`, `chess960`, `fromPosition` and others.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Variant {
    /// Key such as `standard`.
    #[serde(default)]
    pub key: String,
}

/// A challenge as the event stream sends it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Challenge {
    /// Id; the game gets the same id when it is accepted.
    pub id: String,
    /// Who challenges.
    #[serde(default)]
    pub challenger: Option<Player>,
    /// Who is challenged.
    #[serde(default)]
    pub dest_user: Option<Player>,
    /// Rated or casual.
    #[serde(default)]
    pub rated: bool,
    /// `blitz`, `rapid`, `correspondence` and so on.
    #[serde(default)]
    pub speed: String,
    /// Clock or days.
    #[serde(default)]
    pub time_control: TimeControl,
    /// The variant.
    #[serde(default)]
    pub variant: Variant,
    /// The challenger's colour choice: `white`, `black` or `random`.
    #[serde(default)]
    pub color: String,
}

impl Challenge {
    /// One line for a note or a tool result.
    pub fn describe(&self) -> String {
        let who = self
            .challenger
            .as_ref()
            .map_or_else(|| "someone".to_owned(), Player::shown);
        let control = match self.time_control.kind.as_str() {
            "clock" => clock(self.time_control.limit, self.time_control.increment)
                .unwrap_or_else(|| "clock".into()),
            "correspondence" => format!(
                "{} days per move",
                self.time_control.days_per_turn.unwrap_or(0)
            ),
            _ => "no clock".into(),
        };
        format!(
            "challenge {id} from {who}: {rated} {speed} {control}, {variant}, challenger's colour {color}",
            id = self.id,
            rated = if self.rated { "rated" } else { "casual" },
            speed = self.speed,
            variant = self.variant.key,
            color = if self.color.is_empty() {
                "random"
            } else {
                &self.color
            },
        )
    }
}

/// A challenge Sintra sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChallengeRequest {
    /// The Lichess username to challenge.
    pub username: String,
    /// Rated or casual.
    pub rated: bool,
    /// Initial time and increment in seconds; correspondence when `None`.
    pub clock: Option<(u32, u32)>,
    /// Days per move for correspondence, when there is no clock.
    pub days: Option<u32>,
    /// `white`, `black` or `random`.
    pub color: String,
}

impl ChallengeRequest {
    /// Checks the values against what Lichess accepts.
    pub fn validate(&self) -> Result<(), LichessError> {
        let name_ok = (2..=30).contains(&self.username.len())
            && self
                .username
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !name_ok {
            return Err(LichessError::Invalid(format!(
                "{:?} is not a Lichess username",
                self.username
            )));
        }
        if !matches!(self.color.as_str(), "white" | "black" | "random") {
            return Err(LichessError::Invalid(
                "color must be white, black or random".into(),
            ));
        }
        if let Some((limit, increment)) = self.clock {
            let limit_ok = SHORT_LIMITS.contains(&limit) || (limit % 60 == 0 && limit <= MAX_LIMIT);
            if !limit_ok || increment > MAX_INCREMENT || limit + increment == 0 {
                return Err(LichessError::Invalid(
                    "the clock takes minutes 0.25, 0.5, 0.75, 1, 1.5 or whole minutes up to 180, and an increment of 0-60 s; 0+0 is not allowed".into(),
                ));
            }
        }
        if let Some(days) = self.days
            && (self.clock.is_some() || !DAYS.contains(&days))
        {
            return Err(LichessError::Invalid(
                "days must be 1, 2, 3, 5, 7, 10 or 14 and without a clock".into(),
            ));
        }
        Ok(())
    }

    /// The form fields Lichess reads.
    pub fn form(&self) -> Vec<(&'static str, String)> {
        let mut form = vec![
            ("rated", self.rated.to_string()),
            ("color", self.color.clone()),
            ("variant", "standard".to_owned()),
        ];
        if let Some((limit, increment)) = self.clock {
            form.push(("clock.limit", limit.to_string()));
            form.push(("clock.increment", increment.to_string()));
        } else if let Some(days) = self.days {
            form.push(("days", days.to_string()));
        }
        form
    }
}
