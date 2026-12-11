//! Lichess through its Bot API: challenges, games and moves of a BOT
//! account (docs/lichess.md).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Where game events are announced.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LichessReply {
    /// The conversation where a `lichess.*` tool was last used; the
    /// owner's direct messages until one is.
    #[default]
    Last,
    /// Always the owner's direct messages.
    Dm,
}

/// The `[lichess]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct LichessConfig {
    /// Offer the `lichess.*` tools and follow the account's events.
    pub enabled: bool,
    /// The Lichess server; another address only for tests or a mirror.
    pub base_url: String,
    /// Where challenges, the opponent's moves and Sintra's replies are
    /// announced.
    pub reply_to: LichessReply,
    /// Known players: Lichess username to the `acl.toml` person id.
    /// Challenges from anyone else are left unanswered.
    pub players: BTreeMap<String, String>,
    /// Accept challenges from known players without asking.
    pub auto_accept: bool,
}

impl LichessConfig {
    /// Name of the API token in the environment or `sintra.secrets.toml`.
    pub const TOKEN: &str = "LICHESS_TOKEN";

    /// Checks the server address and the player names.
    pub fn validate(&self) -> Result<(), String> {
        let url = self.base_url.as_str();
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return Err("lichess.base_url must be an http(s) address".into());
        }
        let bad = self.players.iter().find(|(name, person)| {
            let name_ok = (2..=30).contains(&name.len())
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
            !name_ok || person.trim().is_empty()
        });
        match bad {
            Some((name, _)) => Err(format!(
                "lichess.players: {name:?} must be a Lichess username mapped to a person id"
            )),
            None => Ok(()),
        }
    }

    /// The `acl.toml` person behind a Lichess username, case-insensitive
    /// as Lichess usernames are.
    pub fn person_of(&self, username: &str) -> Option<&str> {
        self.players
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(username))
            .map(|(_, person)| person.as_str())
    }
}

impl Default for LichessConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            base_url: "https://lichess.org".into(),
            reply_to: LichessReply::Last,
            players: BTreeMap::new(),
            auto_accept: false,
        }
    }
}
