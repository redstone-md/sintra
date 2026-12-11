//! People and clocks as Lichess describes them.

use serde::Deserialize;

/// A player of a challenge or a game; Lichess's AI has no id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    /// Lowercase id.
    #[serde(default)]
    pub id: Option<String>,
    /// Username in challenges.
    #[serde(default)]
    pub name: Option<String>,
    /// Username in the account's game list.
    #[serde(default)]
    pub username: Option<String>,
    /// Title, `BOT` for bots.
    #[serde(default)]
    pub title: Option<String>,
    /// Rating in the game's speed.
    #[serde(default)]
    pub rating: Option<u32>,
    /// Level of Lichess's AI opponent.
    #[serde(default)]
    pub ai_level: Option<u8>,
}

impl Player {
    /// The name to show and to call the player by.
    pub fn shown(&self) -> String {
        let name = self
            .name
            .as_deref()
            .or(self.username.as_deref())
            .or(self.id.as_deref());
        match (name, self.ai_level) {
            (Some(name), _) => match self.rating {
                Some(rating) => format!("{name} ({rating})"),
                None => name.to_owned(),
            },
            (None, Some(level)) => format!("Lichess AI level {level}"),
            (None, None) => "anonymous".into(),
        }
    }

    /// The username or id, without the rating.
    pub fn handle(&self) -> Option<&str> {
        self.name
            .as_deref()
            .or(self.username.as_deref())
            .or(self.id.as_deref())
    }

    /// Whether this is the account `id`.
    pub fn is(&self, id: &str) -> bool {
        self.id
            .as_deref()
            .is_some_and(|own| own.eq_ignore_ascii_case(id))
            || self.handle().is_some_and(|h| h.eq_ignore_ascii_case(id))
    }
}

/// A clock in seconds: `limit+increment`.
pub fn clock(limit: Option<u32>, increment: Option<u32>) -> Option<String> {
    let limit = limit?;
    let minutes = match limit {
        0..=59 => format!("{limit}s"),
        _ if limit % 60 == 0 => (limit / 60).to_string(),
        _ => format!("{:.1}", f64::from(limit) / 60.0),
    };
    Some(format!("{minutes}+{}", increment.unwrap_or(0)))
}
