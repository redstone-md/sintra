//! The Lichess account behind the token.

use serde::Deserialize;

/// `GET /api/account`, the fields Sintra reads.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Account {
    /// Lowercase id.
    pub id: String,
    /// Username as written.
    pub username: String,
    /// `BOT` for a bot account; GM, IM and others for titled players.
    #[serde(default)]
    pub title: Option<String>,
}

impl Account {
    /// Whether the account may use the Bot API.
    pub fn is_bot(&self) -> bool {
        self.title.as_deref() == Some("BOT")
    }
}
